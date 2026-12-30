<div align="center">

<img src="assets/katie-logo-light.svg" width="100%" alt="KaTie 淺色極客風格 Logo">

# 咔貼 KaTie

**一咔即貼。原生、輕量、免安裝的 Windows 截圖、貼圖與標註工具。**

[English](../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

[![最新版本](https://img.shields.io/github/v/release/hackerjackL/katie?style=flat-square&color=2563EB&label=%E7%89%88%E6%9C%AC)](https://github.com/hackerjackL/katie/releases)
[![AtomGit 鏡像](https://img.shields.io/badge/AtomGit-%E9%8F%A1%E5%83%8F-0891B2?style=flat-square)](https://atomgit.com/lhwLHWjackL/katie)
[![系統](https://img.shields.io/badge/Windows%2010%20%2F%2011-x64-7C3AED?style=flat-square)](https://github.com/hackerjackL/katie/releases)
[![授權](https://img.shields.io/badge/%E6%8E%88%E6%AC%8A-MIT-059669?style=flat-square)](../LICENSE)

</div>

KaTie（咔貼）基於 MIT 授權的 [sniplite](https://github.com/MrTangLuyao/sniplite) 原生程式碼基線建構，保留其高效能 Windows 擷取、自繪 UI、貼圖與標註引擎，並加入 KaTie 的品牌、預設工作流程與免安裝發佈改造，以及 GitHub / AtomGit 雙來源自動更新。

## 功能

- **區域截圖**：`F1` 呼叫，支援視窗／控制項智慧辨識、八向縮放、選取區旋轉、像素級微調。
- **放大鏡與取色**：4× 放大鏡即時顯示像素座標、HEX/RGB，點擊即可複製顏色。
- **完整標註**：矩形、橢圓、直線、箭頭、畫筆、螢光筆、馬賽克、文字、序號、聚光燈、放大鏡等。
- **貼圖**：`F3` 將剪貼簿圖片或 Unicode 文字貼到桌面；支援縮放、旋轉、透明度、穿透與再次編輯。
- **歷史記錄**：截圖與關閉的貼圖共用有界歷史，可快速恢復。
- **視覺化快速鍵**：從系統匣選單開啟偏好設定，點擊快速鍵欄位直接錄製，支援衝突偵測與交易式更新。
- **Unicode**：中文、Emoji、組合字元與輸入法文字皆以 UTF-8 處理。
- **命令列**：支援腳本化截圖、貼圖、取色、匯出與編輯。

## KaTie 自有增強

- **選取後自動複製原圖**：進入標註前自動把未標註截圖寫入剪貼簿；按 Esc 取消標註後原圖仍保留。可在偏好設定 → 截圖中關閉。
- **貼圖智慧吸附**：拖曳貼圖時自動吸附螢幕工作區邊緣、中心線以及其他貼圖的邊緣／中心，按住 Alt 可暫時停用。
- **貼圖位置鎖定**：右鍵貼圖可鎖定／解鎖位置；鎖定後禁止拖曳、縮放與方向鍵移動。
- **新貼圖預設不透明度**：可在偏好設定 → 貼圖中設定，新建貼圖直接使用該透明度。
- **單鍵標註工具**：R 矩形、E 橢圓、L 直線、P 畫筆、M 馬賽克、T 文字；W/A/S/D 仍保留方向微調。
- **Snipaste 式工作流程**：F1 截圖，F3 在遮罩中直接貼圖，Enter/Ctrl+Enter 複製，Esc 取消。
- **Release 自動更新**：優先讀取 GitHub Release，GitHub 無法連線時自動回退到 AtomGit Release。下載後校驗 SHA-256，免安裝版就地替換 `katie.exe` 並重新啟動；可在 `katie.ini` 的 `auto_update` 或偏好設定中關閉。
- **原生極簡 UI**：沿用 sniplite 的自繪工具列、屬性列、選取區手柄與放大鏡，不依賴 Electron、WebView 或 egui。
- **免安裝優先**：`portable_extreme` 單檔 release 約數百 KiB，無安裝程式、無執行時下載、無主控台視窗。
- **按需與低閒置**：原生訊息迴圈、髒矩形合成、快取圖層與事件喚醒，避免持續輪詢。

## 預設快速鍵

| 快速鍵 | 功能 |
| --- | --- |
| `F1` | 區域截圖 |
| `Shift+F1` | 儲存游標所在螢幕 |
| `F3` | 剪貼簿圖片／文字貼圖；截圖遮罩中直接貼出選取區 |
| `Shift+F3` | 顯示／隱藏全部貼圖 |
| `Enter` / `Ctrl+Enter` | 複製目前選取區並結束標註 |
| `Ctrl+C` | 複製目前選取區 |
| `Ctrl+S` | 儲存目前選取區 |
| `Ctrl+T` | 貼出目前選取區 |
| `Ctrl+Z` / `Ctrl+Y` | 復原／重做 |
| `Space` | 編輯貼圖 |
| `Esc` | 取消或關閉目前操作 |

快速鍵可在系統匣選單的 **偏好設定 → 快速鍵** 中修改。

## 下載

| 檔案 | 說明 |
| --- | --- |
| `katie.exe` | 單檔免安裝主程式 |
| `katie-portable.zip` | 免安裝包：`katie.exe`、`README.md`、`config.example.ini` |

- GitHub Releases：<https://github.com/hackerjackL/katie/releases>
- AtomGit Releases（國內鏡像）：<https://atomgit.com/lhwLHWjackL/katie/releases>

解壓即用，無需安裝。預設設定儲存在 `%APPDATA%\KaTie\katie.ini`，不會在桌面等目錄留下檔案；如需完全可攜，將 `config.example.ini` 複製為 `katie.ini` 放在 `katie.exe` 旁即可優先使用它。偏好與工具狀態會批次暫存，在關閉偏好設定或結束 KaTie 時一次寫入。

## 自動更新

KaTie 會在背景檢查新版本（啟動 15 秒後檢查一次，之後每天一次），發現新版本時顯示系統匣通知。更新流程：

1. 先讀取 GitHub Release 的最新穩定標籤；失敗則改問 AtomGit Release API。
2. 從同一來源取得該標籤對應的 Release 中繼資料。
3. 下載 `katie.exe`，並依中繼資料校驗檔案大小與 SHA-256。
4. 原子替換目前的執行檔並重新啟動 KaTie。

```powershell
.\katie.exe update --json                        # 檢查更新（GitHub 優先，AtomGit 回退）
.\katie.exe update --source github --json        # 強制走 GitHub
.\katie.exe update --source atomgit --json       # 強制走 AtomGit
.\katie.exe update --install --json              # 下載、校驗並安裝
```

偵錯時可設定環境變數 `KATIE_UPDATE_FORCE_ATOMGIT=1` 強制走 AtomGit。`katie status --json` 也會回傳 `update.auto` 與待安裝的 `update.available` 標籤。

## 建置免安裝版本

需要 Zig 0.17.1。

```powershell
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

產物：

- `zig-out\bin\katie.exe` — 單檔免安裝主程式
- 根目錄 `katie.exe` — 免安裝腳本同步的根目錄副本

建議直接執行免安裝打包腳本：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
```

同時產生：

- `dist\katie-portable.zip`
- `dist\katie-portable\katie.exe`
- `dist\katie-portable\README.md`
- `dist\katie-portable\config.example.ini`

## 測試與 CI

```powershell
zig fmt --check build.zig build.zig.zon src scripts
zig build test -Dedition=portable_extreme
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

GitHub Actions 的 Windows Runner 會執行格式檢查、上游與 KaTie 單元測試、release 建置、免安裝打包，並上傳 `katie-portable.zip`。

真實快速鍵冒煙測試（會暫時註冊 F1，請先關閉其他 KaTie 實例）：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\smoke-hotkey.ps1
```

效能基準（預設 DXGI，可加 `-Backend gdi` 對比）：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\benchmark.ps1 -Runs 10 -Warmup 2
```

![KaTie 截圖效能](assets/katie-performance-light.svg)

命令列自我檢查：

```powershell
.\zig-out\bin\katie.exe capture --full --out .\dist\katie-selftest.png
.\zig-out\bin\katie.exe version
.\zig-out\bin\katie.exe status --json
.\zig-out\bin\katie.exe quit
```

## 專案結構

```text
src/
├── main.zig                 # 共用核心 C ABI
├── core/                    # 設定、快速鍵、CLI、INI、事件、更新狀態機
├── capture/                 # 截圖狀態機、選取區、放大鏡、貼圖、歷史
├── editor/                  # 標註圖元、歷史、文字、工具
├── graphics/                # CPU/SIMD 像素、繪製、變換、PNG
├── ui/                      # 自繪工具列、屬性列、偏好設定、圖示
├── platform/windows/        # Win32 宿主、DXGI/GDI/WGC、剪貼簿、貼圖、更新器
└── record/                  # 螢幕錄影與 GIF
```

## 設計參考

- [Snipaste](https://snipaste.com/)：F1/F3 工作流程、貼圖互動與截圖工具列佈局。
- [sniplite](https://github.com/MrTangLuyao/sniplite)：KaTie 的直接程式碼基線，MIT 授權。
- [ksnip](https://github.com/ksnip/ksnip)：截圖標註工具列與動作組織。
- [Snow Shot](https://github.com/mg-chao/snow-shot)：浮動工具面板、主題色與選取區工具呈現。

## 作者

由 lhwLHWjackL 維護 — [AtomGit](https://atomgit.com/lhwLHWjackL) · [GitHub](https://github.com/hackerjackL) · <1832259@aliyun.com>

## 授權

KaTie 繼承 sniplite 的 [MIT License](../LICENSE)。上游版權與修改說明見 [NOTICE.md](../NOTICE.md)。

KaTie 的 Logo、圖示與品牌視覺均為原創設計，詳見 [NOTICE.md](../NOTICE.md)。
