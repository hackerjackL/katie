<div align="center">

<img src="docs/assets/katie-logo-light.svg" width="100%" alt="KaTie — light geek-style logo">

# KaTie · 咔贴

**Snap, pin and annotate — a native, lightweight, portable screenshot tool for Windows.**

[English](README.md) · [简体中文](docs/README.zh-CN.md) · [繁體中文](docs/README.zh-TW.md) · [日本語](docs/README.ja.md) · [한국어](docs/README.ko.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md)

[![Latest release](https://img.shields.io/github/v/release/hackerjackL/katie?style=flat-square&color=2563EB)](https://github.com/hackerjackL/katie/releases)
[![AtomGit mirror](https://img.shields.io/badge/AtomGit-mirror-0891B2?style=flat-square)](https://atomgit.com/lhwLHWjackL/katie)
[![Platform](https://img.shields.io/badge/Windows%2010%20%2F%2011-x64-7C3AED?style=flat-square)](#download)
[![License](https://img.shields.io/badge/License-MIT-059669?style=flat-square)](LICENSE)

</div>

KaTie (咔贴, "ka-tie", a pun on "snap and paste") is built on the MIT-licensed [sniplite](https://github.com/MrTangLuyao/sniplite) native codebase. It keeps the high-performance Windows capture pipeline, self-drawn UI, pin windows and annotation engine, and adds KaTie branding, its own workflow defaults, portable releases and a dual-source updater.

## Features

- **Region capture** — press `F1`; window and control detection, eight-way resize, selection rotation and pixel-level nudging.
- **Magnifier and color picker** — a 4× magnifier with live coordinates and HEX/RGB values; click to copy a color.
- **Annotations** — rectangle, ellipse, line, arrow, pen, marker, mosaic, text, numbering, spotlight, lens and more.
- **Pins** — press `F3` to pin a clipboard image or Unicode text; zoom, rotate, change opacity, click through and re-edit.
- **History** — captures and closed pins share a bounded history for quick restore.
- **Visual hotkeys** — record shortcuts directly in Preferences, with conflict detection and transactional updates.
- **Unicode everywhere** — Chinese, emoji, combining marks and IME text are handled as UTF-8 end to end.
- **Command line** — scripted capture, pinning, color picking, export and editing.

## What KaTie adds

- **Auto-copy the original** — the unannotated screenshot goes to the clipboard before annotation starts, so cancelling the editor still leaves a usable capture. Can be turned off in Preferences → Capture.
- **Smart pin snapping** — dragging a pin snaps to work-area edges and center lines as well as other pins' edges and centers; hold `Alt` to bypass.
- **Position lock** — right-click a pin to lock or unlock its position; locked pins ignore dragging, resizing and arrow-key movement.
- **Default pin opacity** — choose the opacity new pins start with in Preferences → Pin.
- **Single-key tool aliases** — `R` rectangle, `E` ellipse, `L` line, `P` pen, `M` mosaic, `T` text; `W/A/S/D` remain available for nudging.
- **Snipaste-style workflow** — `F1` capture, `F3` pin from the overlay, `Enter`/`Ctrl+Enter` copy, `Esc` cancel.
- **Release auto-update** — checks GitHub Releases first and falls back to AtomGit Releases when GitHub is unreachable. Downloads are verified with SHA-256; portable builds replace `katie.exe` in place and restart. Turn it off with `auto_update=0` in `katie.ini` or in Preferences.
- **Native minimal UI** — reuses sniplite's self-drawn toolbar, property bar, selection handles and magnifier; no Electron, WebView or egui.
- **Portable first** — the `portable_extreme` release is a single executable of a few hundred KiB with no installer, no runtime downloads and no console window.
- **Low idle cost** — native message loop, dirty-rectangle compositing, cached layers and event-driven wakeups instead of polling.

## Default shortcuts

| Shortcut | Action |
| --- | --- |
| `F1` | Region capture |
| `Shift+F1` | Save the screen under the cursor |
| `F3` | Pin clipboard image/text; pin the selection from the capture overlay |
| `Shift+F3` | Show/hide all pins |
| `Enter` / `Ctrl+Enter` | Copy the current selection and finish annotating |
| `Ctrl+C` | Copy the current selection |
| `Ctrl+S` | Save the current selection |
| `Ctrl+T` | Pin the current selection |
| `Ctrl+Z` / `Ctrl+Y` | Undo / redo |
| `Space` | Edit a pin |
| `Esc` | Cancel or close the current action |

Shortcuts can be changed in **Preferences → Hotkeys** from the tray menu.

## Download

| File | Description |
| --- | --- |
| `katie.exe` | Single-file portable executable |
| `katie-portable.zip` | Portable bundle: `katie.exe`, `README.md`, `config.example.ini` |

- GitHub Releases: <https://github.com/hackerjackL/katie/releases>
- AtomGit Releases (mirror for mainland China): <https://atomgit.com/lhwLHWjackL/katie/releases>

Unzip and run — no installation needed. Settings are stored in `%APPDATA%\KaTie\katie.ini`; place a `katie.ini` next to `katie.exe` (for example copied from `config.example.ini`) to run in fully portable mode. Preference and tool changes are batched and written once when Preferences closes or KaTie exits.

## Auto update

KaTie checks for a newer release in the background (15 seconds after startup, then once a day) and shows a tray notification when one is available. The updater:

1. Reads the latest stable tag from GitHub Releases; if that fails, it asks the AtomGit Releases API instead.
2. Fetches the release metadata for that exact tag from the same source.
3. Downloads `katie.exe`, verifies its size and SHA-256 digest from the release metadata.
4. Replaces the running executable atomically and restarts KaTie.

```powershell
.\katie.exe update --json                        # check (GitHub first, AtomGit fallback)
.\katie.exe update --source github --json        # force GitHub
.\katie.exe update --source atomgit --json       # force AtomGit
.\katie.exe update --install --json              # download, verify and install
```

Set `KATIE_UPDATE_FORCE_ATOMGIT=1` to force the AtomGit path for testing. `katie status --json` also reports `update.auto` and the pending `update.available` tag.

## Build the portable edition

Requires Zig 0.17.1.

```powershell
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

Outputs:

- `zig-out\bin\katie.exe` — single-file portable executable
- `katie.exe` in the repository root — copy synced by the portable script

Or run the packaging script:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
```

It also produces:

- `dist\katie-portable.zip`
- `dist\katie-portable\katie.exe`
- `dist\katie-portable\README.md`
- `dist\katie-portable\config.example.ini`

## Tests and CI

```powershell
zig fmt --check build.zig build.zig.zon src scripts
zig build test -Dedition=portable_extreme
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

GitHub Actions runs the format check, the upstream and KaTie unit tests, the release build and portable packaging on a Windows runner, then uploads `katie-portable.zip`.

Real hotkey smoke test (registers `F1` temporarily — close other KaTie instances first):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\smoke-hotkey.ps1
```

Capture benchmark (DXGI by default; add `-Backend gdi` to compare):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\benchmark.ps1 -Runs 10 -Warmup 2
```

The latest measured results live in [`docs/benchmark-results.json`](docs/benchmark-results.json); run `python scripts/generate-brand.py` to refresh the chart after a new benchmark.

![KaTie capture performance](docs/assets/katie-performance-light-en.svg)

CLI self-check:

```powershell
.\zig-out\bin\katie.exe capture --full --out .\dist\katie-selftest.png
.\zig-out\bin\katie.exe version
.\zig-out\bin\katie.exe status --json
.\zig-out\bin\katie.exe quit
```

## Project structure

```text
src/
├── main.zig                 # shared core C ABI
├── core/                    # config, hotkeys, CLI, INI, events, update state machine
├── capture/                 # capture session, selection, magnifier, pins, history
├── editor/                  # annotation shapes, history, text, tools
├── graphics/                # CPU/SIMD pixels, drawing, transforms, PNG
├── ui/                      # self-drawn toolbar, property bar, preferences, icons
├── platform/windows/        # Win32 host, DXGI/GDI/WGC, clipboard, pins, updater
└── record/                  # screen recording and GIF
```

## Design references

- [Snipaste](https://snipaste.com/) — F1/F3 workflow, pin interaction and capture toolbar layout.
- [sniplite](https://github.com/MrTangLuyao/sniplite) — KaTie's direct code base, MIT licensed.
- [ksnip](https://github.com/ksnip/ksnip) — annotation toolbar and action organization.
- [Snow Shot](https://github.com/mg-chao/snow-shot) — floating tool panel, accent colors and selection tools.

## Author

Maintained by lhwLHWjackL — [AtomGit](https://atomgit.com/lhwLHWjackL) · [GitHub](https://github.com/hackerjackL) · <1832259@aliyun.com>

## License

KaTie inherits sniplite's [MIT License](LICENSE). Upstream copyright and modification notes are in [NOTICE.md](NOTICE.md).

The KaTie logo, icon and brand artwork are original KaTie designs drawn from scratch (see [NOTICE.md](NOTICE.md)).
