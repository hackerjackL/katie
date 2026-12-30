# 咔贴 KaTie

> 一咔即贴。一个轻快、免安装的 Windows 截图、贴图与标注工具。

纯 Rust 实现的 Windows 截图、剪贴板贴图与标注工具。UI 使用 **egui/eframe**，贴图使用 **Win32 Layered Window**，不依赖 Electron、Tauri 或 WebView。

## 功能

| 默认快捷键 | 功能 |
| --- | --- |
| **F1** | 区域截图：覆盖光标所在显示器，拖拽框选，双击全屏，Enter 进入标注，Esc 取消 |
| **F3** | 将剪贴板图片或 Unicode 文本贴到桌面 |
| **F3（截图遮罩中）** | 直接将当前选区贴图 |
| **Ctrl+Enter（截图遮罩中）** | 直接复制当前选区，不进入标注 |
| **Ctrl+Enter** | 将标注结果复制到剪贴板 |
| **Ctrl+Z / Ctrl+Y** | 撤销 / 重做标注 |

标注工具包含矩形、椭圆、箭头、直线、画笔、马赛克和文字，支持颜色、粗细与马赛克块大小调节。

贴图窗口支持：

- 左键拖动、滚轮以光标为锚点缩放
- **Ctrl+滚轮**调节透明度
- 右键旋转 90°、鼠标穿透、关闭、关闭所有贴图
- 中键或 Esc 关闭
- 穿透后可通过托盘菜单“贴图恢复可交互”恢复

## 自研增强

- **截图后自动复制原图**：默认开启，随后可继续标注；Ctrl+Enter 用标注结果替换剪贴板图片。
- **可视化快捷键录制**：点击“点击录制”后直接按下组合键，支持 F1–F24、字母、数字、方向键和常用符号。
- **事务式热键更新**：先注册新快捷键，再移除旧快捷键；失败自动回滚，避免旧快捷键失效。
- **Unicode 文本处理**：中文、Emoji、组合字符保持完整；CRLF/CR 统一为 LF，配置支持 UTF-8 BOM。
- **低空闲占用**：egui 按需重绘，事件桥接线程阻塞等待，贴图线程使用 Win32 事件唤醒，无 10ms 空转轮询。
- **直接 GDI 截图**：一次 `BitBlt` 抓取物理像素，避免重复枚举显示器；截图工作线程常驻复用。
- **贴图位图缓存**：旋转或缩放变化时才重采样，调节透明度只重新提交缓存位图。
- **截图放大镜与取色**：框选时显示 4× GPU 采样放大镜、像素坐标和 HEX 颜色。
- **浮动截图操作栏**：选区完成后可直接标注、贴图或复制，无需先进入编辑器。

## 构建免安装版本

需要 Rust 1.95+（edition 2024）和 Windows。

```powershell
cargo build --release --locked
```

产物是**单个免安装 exe**，双击即用，不写注册表，也不要求安装目录：

- `target\release\katie.exe`
- 根目录 `katie.exe`

推荐使用便携打包脚本：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
```

脚本会生成：

- `dist\katie-portable.zip` — 可直接分发的便携包
- `dist\katie-portable\katie.exe` — 便携目录中的主程序
- `dist\katie-portable\README.md`
- `dist\katie-portable\config.example.json`

程序启动后会在 **exe 旁边**创建 `config.json`。请将便携包放在可写目录；配置使用 UTF-8 JSON，支持 `capture_hotkey`、`pin_hotkey` 和 `auto_copy_capture`。

## 测试

```powershell
cargo fmt --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release --locked
```

当前包含 49 个单元测试，覆盖 GDI 像素转换、多屏坐标、Unicode/CRLF/BOM、热键解析与冲突、撤销重做、椭圆/直线栅格化、贴图缓存和快捷键录制映射。

CI 使用 Windows Runner 执行格式检查、Clippy、全部单元测试、release 构建和便携打包，并上传 `katie-portable.zip`。

本地沙箱与真实热键测试：

```powershell
# 不注册全局热键的交互式沙箱
cargo run -- --sandbox

# 无窗口、无热键、无剪贴板扰动的系统自检
cargo run -- --self-test

# 全部自动化测试通过后，在独立目录注册真实 F1 热键测试
powershell -ExecutionPolicy Bypass -File scripts\smoke-hotkey.ps1
```

剪贴板往返测试需要交互式桌面会话，并会临时改写系统剪贴板：

```powershell
cargo test --test clipboard_roundtrip -- --ignored --test-threads=1
```

### 手动冒烟清单

- [ ] F1 在 100% / 150% 混合 DPI 双屏上截取光标所在屏，区域与屏幕对齐
- [ ] 框选后原图自动进入剪贴板，Enter 进入标注
- [ ] 五种标注工具、撤销/重做、Ctrl+Enter 复制到画图验证
- [ ] F3 贴图片、多行中文文本和 Emoji
- [ ] 贴图拖动、缩放、透明度、旋转、穿透与恢复
- [ ] 设置中录制新快捷键，旧键失效、新键生效，重启后保持
- [ ] 托盘退出后进程干净结束，所有贴图关闭

## 项目结构

```text
src/
├── main.rs            # 入口：Per-Monitor V2 DPI、单实例、eframe 启动
├── app.rs             # 状态机、截图/标注/设置 UI、可视化热键录制
├── events.rs          # 热键与托盘事件桥接，按需唤醒 egui
├── clipboard.rs       # 图片/Unicode 文本读取、换行规范化、图片复制
├── config.rs          # exe 旁 UTF-8 配置、BOM 兼容、原子保存
├── hotkey.rs          # global-hotkey 解析、冲突校验、事务式更新
├── tray.rs            # 托盘图标与菜单
├── font.rs            # 系统字体加载、CJK 排版与文字栅格化
├── capture/
│   ├── mod.rs
│   └── screen.rs      # Win32 多屏枚举、GDI BitBlt 截图
├── editor/
│   ├── mod.rs         # egui 标注编辑器
│   ├── shape.rs       # Rect/Arrow/Stroke/Mosaic/Text 图元
│   ├── tools.rs       # 工具与拖拽交互
│   ├── history.rs     # 有界撤销/重做
│   └── raster.rs      # tiny-skia 栅格化、马赛克、旋转、预乘
└── pin/
    ├── mod.rs         # 贴图命令通道与 Win32 事件唤醒
    ├── window.rs      # Layered Window、缓存位图、拖动/缩放/透明度/穿透
    └── text_note.rs   # Unicode 文本便签
```

## 关键设计

- **截图**：Win32 枚举显示器物理矩形与 DPI，GDI `BitBlt` 直接输出 top-down BGRA，再原地转换为 RGBA。
- **标注**：交互预览由 egui 绘制；确认后用 tiny-skia 在原始分辨率重新栅格化，经 arboard 写入 PNG 与 CF_DIBV5。
- **贴图**：独立线程拥有全部 Layered Window，命令通过 channel + Win32 Event 唤醒；缓存预乘 BGRA，透明度变化不重新采样。
- **事件**：热键使用 global-hotkey，托盘使用 tray-icon/muda；后台桥接线程仅在事件到达时调用 `RedrawWindow`。
- **便携**：单实例、无控制台窗口、配置紧邻 exe；release 启用 LTO、单 codegen unit、strip 和 panic abort。

## 依赖

主要复用成熟开源库：eframe/egui、arboard、global-hotkey、tray-icon、tiny-skia、fontdue、image、serde 和 windows。

## 设计参考

- [Snipaste](https://snipaste.com/)：F1/F3 工作流、贴图交互与截图工具布局。
- [ksnip](https://github.com/ksnip/ksnip)：截图标注工具栏、复制/保存动作组织。
- [Snow Shot](https://github.com/mg-chao/snow-shot)：浮动工具面板、主题色与选区工具呈现。
- [ShotX](https://github.com/SunnyCapturer/ShotX)：截图工具视觉与便携打包实践。

KaTie 复用上述项目的交互与设计模式，底层实现保持自有 Rust 代码，并针对 Windows GDI、egui 按需重绘和低空闲占用重新设计。

## 已知边界

- 截图范围为光标所在显示器，暂不支持跨屏拼接。
- 标注画布按窗口适配缩放，超大图上的点击精度受窗口尺寸限制。
- 文字预览与最终 fontdue 栅格化结果可能存在轻微差异。
- 当前面向 Windows 10/11。
