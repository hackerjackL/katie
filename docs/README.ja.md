<div align="center">

<img src="assets/katie-logo-light.svg" width="100%" alt="KaTie ライトでギークなロゴ">

# KaTie（カティ）

**撮って、貼って、描き込む。Windows 向けのネイティブで軽量なポータブルスクリーンショットツール。**

[English](../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

[![最新リリース](https://img.shields.io/github/v/release/hackerjackL/katie?style=flat-square&color=2563EB&label=Release)](https://github.com/hackerjackL/katie/releases)
[![AtomGit ミラー](https://img.shields.io/badge/AtomGit-%E3%83%9F%E3%83%A9%E3%83%BC-0891B2?style=flat-square)](https://atomgit.com/lhwLHWjackL/katie)
[![対応 OS](https://img.shields.io/badge/Windows%2010%20%2F%2011-x64-7C3AED?style=flat-square)](https://github.com/hackerjackL/katie/releases)
[![ライセンス](https://img.shields.io/badge/License-MIT-059669?style=flat-square)](../LICENSE)

</div>

KaTie は MIT ライセンスの [sniplite](https://github.com/MrTangLuyao/sniplite) ネイティブコードベースを基に構築されています。高性能な Windows キャプチャパイプライン、自前描画の UI、ピンウィンドウ、注釈エンジンを引き継ぎ、KaTie のブランディング、独自のワークフローデフォルト、ポータブルリリース、GitHub / AtomGit の二重ソース自動更新を追加しました。

## 機能

- **範囲キャプチャ** — `F1` で起動。ウィンドウ／コントロール認識、8 方向リサイズ、選択範囲の回転、ピクセル単位の微調整。
- **ルーペとカラーピッカー** — 4× ルーペで座標と HEX/RGB をリアルタイム表示。クリックで色をコピー。
- **注釈** — 矩形、楕円、直線、矢印、ペン、マーカー、モザイク、テキスト、番号、スポットライト、レンズなど。
- **ピン** — `F3` でクリップボードの画像や Unicode テキストを画面に固定。拡大縮小、回転、不透明度、クリック透過、再編集に対応。
- **履歴** — キャプチャと閉じたピンは共通の履歴に保存され、すばやく復元できます。
- **ビジュアルホットキー** — 環境設定でショートカットを直接録画。競合検出とトランザクション更新に対応。
- **Unicode 対応** — 中国語、絵文字、結合文字、IME テキストを UTF-8 で一貫して処理します。
- **コマンドライン** — スクリプトによるキャプチャ、ピン、色取得、エクスポート、編集。

## KaTie 独自の強化

- **注釈前の元画像を自動コピー** — 注釈を始める前に未注釈のキャプチャをクリップボードへ。Esc でキャンセルしても元画像が残ります。環境設定 → キャプチャで無効化可能。
- **ピンのスマートスナップ** — ピンをドラッグすると、ワークエリアの端・中央線、他のピンの端・中央に吸着。`Alt` 押下で一時的に無効化。
- **位置ロック** — ピンを右クリックして位置をロック／解除。ロック中はドラッグ、リサイズ、矢印キーでの移動を無効化。
- **ピンの既定の不透明度** — 環境設定 → ピンで、新しいピンの不透明度を設定できます。
- **シングルキーのツールエイリアス** — `R` 矩形、`E` 楕円、`L` 直線、`P` ペン、`M` モザイク、`T` テキスト。`W/A/S/D` は微調整用に残ります。
- **Snipaste 風ワークフロー** — `F1` キャプチャ、`F3` オーバーレイからピン、`Enter`/`Ctrl+Enter` コピー、`Esc` キャンセル。
- **リリース自動更新** — 最初に GitHub Releases を確認し、到達できない場合は AtomGit Releases にフォールバック。ダウンロードは SHA-256 で検証し、ポータブル版は `katie.exe` をその場で置き換えて再起動します。`katie.ini` の `auto_update=0` または環境設定で無効化できます。
- **ネイティブでミニマルな UI** — sniplite の自前描画ツールバー、プロパティバー、選択ハンドル、ルーペを再利用。Electron、WebView、egui は不要です。
- **ポータブル優先** — `portable_extreme` リリースは数百 KiB の単一実行ファイル。インストーラーなし、実行時のダウンロードなし、コンソールウィンドウなし。
- **低いアイドル負荷** — ネイティブメッセージループ、ダーティ矩形合成、レイヤーキャッシュ、イベント駆動の復帰でポーリングを回避します。

## 既定のショートカット

| ショートカット | 動作 |
| --- | --- |
| `F1` | 範囲キャプチャ |
| `Shift+F1` | カーソル下の画面を保存 |
| `F3` | クリップボードの画像／テキストをピン。キャプチャ中は選択範囲をピン |
| `Shift+F3` | すべてのピンを表示／非表示 |
| `Enter` / `Ctrl+Enter` | 現在の選択範囲をコピーして注釈を終了 |
| `Ctrl+C` | 現在の選択範囲をコピー |
| `Ctrl+S` | 現在の選択範囲を保存 |
| `Ctrl+T` | 現在の選択範囲をピン |
| `Ctrl+Z` / `Ctrl+Y` | 元に戻す／やり直す |
| `Space` | ピンを編集 |
| `Esc` | 現在の操作をキャンセル／閉じる |

ショートカットはトレイメニューの **環境設定 → ホットキー** で変更できます。

## ダウンロード

| ファイル | 説明 |
| --- | --- |
| `katie.exe` | 単一ファイルのポータブル実行ファイル |
| `katie-portable.zip` | ポータブルパック：`katie.exe`、`README.md`、`config.example.ini` |

- GitHub Releases：<https://github.com/hackerjackL/katie/releases>
- AtomGit Releases（中国本土向けミラー）：<https://atomgit.com/lhwLHWjackL/katie/releases>

解凍してすぐ使えます。インストールは不要です。設定は既定で `%APPDATA%\KaTie\katie.ini` に保存され、デスクトップなどにファイルを残しません。完全なポータブル動作にしたい場合は、`config.example.ini` を `katie.ini` にコピーして実行ファイルと同じフォルダーに置いてください（そちらが優先されます）。設定とツール状態はまとめて保持され、環境設定を閉じるか KaTie の終了時に一度だけ書き込まれます。

## 自動更新

KaTie はバックグラウンドで新しいリリースを確認し（起動 15 秒後に 1 回、以降は 1 日 1 回）、見つかるとトレイ通知を表示します。更新の流れ：

1. GitHub Releases から最新の安定タグを取得。失敗した場合は AtomGit Releases API に問い合わせます。
2. 同じソースからそのタグのリリースメタデータを取得します。
3. `katie.exe` をダウンロードし、メタデータのサイズと SHA-256 を検証します。
4. 実行中の実行ファイルをアトミックに置き換えて KaTie を再起動します。

```powershell
.\katie.exe update --json                        # 確認（GitHub 優先、AtomGit フォールバック）
.\katie.exe update --source github --json        # GitHub を強制
.\katie.exe update --source atomgit --json       # AtomGit を強制
.\katie.exe update --install --json              # ダウンロード、検証、インストール
```

テスト用に環境変数 `KATIE_UPDATE_FORCE_ATOMGIT=1` で AtomGit を強制できます。`katie status --json` は `update.auto` と保留中の `update.available` タグも返します。

## ポータブル版のビルド

Zig 0.17.1 が必要です。

```powershell
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

出力：

- `zig-out\bin\katie.exe` — 単一ファイルのポータブル実行ファイル
- リポジトリルートの `katie.exe` — ポータブルスクリプトが同期するコピー

パッケージスクリプトを使う場合：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
```

以下も生成されます：

- `dist\katie-portable.zip`
- `dist\katie-portable\katie.exe`
- `dist\katie-portable\README.md`
- `dist\katie-portable\config.example.ini`

## テストと CI

```powershell
zig fmt --check build.zig build.zig.zon src scripts
zig build test -Dedition=portable_extreme
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

GitHub Actions の Windows ランナーでフォーマットチェック、上流と KaTie の単体テスト、リリースビルド、ポータブルパッケージングを実行し、`katie-portable.zip` をアップロードします。

実際のホットキーのスモークテスト（一時的に F1 を登録します。他の KaTie を終了してから実行してください）：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\smoke-hotkey.ps1
```

キャプチャのベンチマーク（既定は DXGI。`-Backend gdi` で比較）：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\benchmark.ps1 -Runs 10 -Warmup 2
```

![KaTie キャプチャ性能](assets/katie-performance-light-en.svg)

CLI セルフチェック：

```powershell
.\zig-out\bin\katie.exe capture --full --out .\dist\katie-selftest.png
.\zig-out\bin\katie.exe version
.\zig-out\bin\katie.exe status --json
.\zig-out\bin\katie.exe quit
```

## プロジェクト構成

```text
src/
├── main.zig                 # 共有コア C ABI
├── core/                    # 設定、ホットキー、CLI、INI、イベント、更新状態
├── capture/                 # キャプチャセッション、選択、ルーペ、ピン、履歴
├── editor/                  # 注釈シェイプ、履歴、テキスト、ツール
├── graphics/                # CPU/SIMD ピクセル、描画、変換、PNG
├── ui/                      # 自前描画ツールバー、プロパティバー、環境設定、アイコン
├── platform/windows/        # Win32 ホスト、DXGI/GDI/WGC、クリップボード、ピン、更新
└── record/                  # 画面録画と GIF
```

## デザインの参考

- [Snipaste](https://snipaste.com/) — F1/F3 ワークフロー、ピン操作、キャプチャツールバーのレイアウト。
- [sniplite](https://github.com/MrTangLuyao/sniplite) — KaTie の直接のコードベース（MIT）。
- [ksnip](https://github.com/ksnip/ksnip) — 注釈ツールバーとアクションの構成。
- [Snow Shot](https://github.com/mg-chao/snow-shot) — フローティングツールパネル、アクセントカラー、選択ツール。

## 作者

lhwLHWjackL がメンテナンス — [AtomGit](https://atomgit.com/lhwLHWjackL) · [GitHub](https://github.com/hackerjackL) · <1832259@aliyun.com>

## ライセンス

KaTie は sniplite の [MIT License](../LICENSE) を継承しています。上流の著作権と変更点は [NOTICE.md](../NOTICE.md) を参照してください。

KaTie のロゴ、アイコン、ブランドアートはすべて KaTie のオリジナルデザインです（[NOTICE.md](../NOTICE.md)）。
