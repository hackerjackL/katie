<div align="center">

<img src="assets/katie-logo-light.svg" width="100%" alt="KaTie 라이트 긱 스타일 로고">

# KaTie (카티)

**찍고, 붙이고, 그린다. Windows용 네이티브 경량 포터블 스크린샷 도구.**

[English](../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

[![최신 릴리스](https://img.shields.io/github/v/release/hackerjackL/katie?style=flat-square&color=2563EB&label=Release)](https://github.com/hackerjackL/katie/releases)
[![AtomGit 미러](https://img.shields.io/badge/AtomGit-%EB%AF%B8%EB%9F%AC-0891B2?style=flat-square)](https://atomgit.com/lhwLHWjackL/katie)
[![지원 OS](https://img.shields.io/badge/Windows%2010%20%2F%2011-x64-7C3AED?style=flat-square)](https://github.com/hackerjackL/katie/releases)
[![라이선스](https://img.shields.io/badge/License-MIT-059669?style=flat-square)](../LICENSE)

</div>

KaTie는 MIT 라이선스 [sniplite](https://github.com/MrTangLuyao/sniplite) 네이티브 코드베이스를 기반으로 만들어졌습니다. 고성능 Windows 캡처 파이프라인, 자체 그리기 UI, 핀 창, 주석 엔진을 그대로 유지하면서 KaTie 브랜딩, 자체 워크플로 기본값, 포터블 릴리스, GitHub / AtomGit 이중 소스 자동 업데이트를 추가했습니다.

## 기능

- **영역 캡처** — `F1`로 실행. 창/컨트롤 인식, 8방향 크기 조절, 선택 영역 회전, 픽셀 단위 미세 조정.
- **돋보기와 색상 추출기** — 4× 돋보기에 좌표와 HEX/RGB 실시간 표시. 클릭하면 색상이 복사됩니다.
- **주석** — 사각형, 타원, 선, 화살표, 펜, 마커, 모자이크, 텍스트, 번호, 스포트라이트, 렌즈 등.
- **핀** — `F3`로 클립보드 이미지나 Unicode 텍스트를 화면에 고정. 확대/축소, 회전, 불투명도, 클릭 통과, 재편집 지원.
- **기록** — 캡처와 닫은 핀이 하나의 기록에 저장되어 빠르게 복원할 수 있습니다.
- **시각적 단축키** — 환경 설정에서 단축키를 직접 녹화. 충돌 감지와 트랜잭션 업데이트 지원.
- **Unicode** — 중국어, 이모지, 결합 문자, IME 텍스트를 UTF-8로 일관되게 처리합니다.
- **명령줄** — 스크립트로 캡처, 핀, 색상 추출, 내보내기, 편집.

## KaTie만의 강화 기능

- **주석 전 원본 자동 복사** — 주석을 시작하기 전에 주석 없는 캡처를 클립보드에 복사하므로 Esc로 취소해도 원본이 남습니다. 환경 설정 → 캡처에서 끌 수 있습니다.
- **핀 스마트 스냅** — 핀을 끌면 작업 영역의 가장자리/중앙선과 다른 핀의 가장자리/중앙에 달라붙습니다. `Alt`를 누르면 일시적으로 해제됩니다.
- **위치 잠금** — 핀을 오른쪽 클릭해 위치를 잠그거나 해제합니다. 잠긴 핀은 끌기, 크기 조절, 방향키 이동을 무시합니다.
- **핀 기본 불투명도** — 환경 설정 → 핀에서 새 핀의 불투명도를 지정할 수 있습니다.
- **단일 키 도구 별칭** — `R` 사각형, `E` 타원, `L` 선, `P` 펜, `M` 모자이크, `T` 텍스트. `W/A/S/D`는 미세 이동용으로 유지됩니다.
- **Snipaste 방식 워크플로** — `F1` 캡처, `F3` 오버레이에서 핀, `Enter`/`Ctrl+Enter` 복사, `Esc` 취소.
- **릴리스 자동 업데이트** — 먼저 GitHub Releases를 확인하고 연결할 수 없으면 AtomGit Releases로 전환합니다. 다운로드는 SHA-256으로 검증하며, 포터블 빌드는 `katie.exe`를 제자리에서 교체하고 다시 시작합니다. `katie.ini`의 `auto_update=0` 또는 환경 설정에서 끌 수 있습니다.
- **네이티브 미니멀 UI** — sniplite의 자체 그리기 도구 모음, 속성 막대, 선택 핸들, 돋보기를 재사용합니다. Electron, WebView, egui가 필요 없습니다.
- **포터블 우선** — `portable_extreme` 릴리스는 수백 KiB의 단일 실행 파일입니다. 설치 프로그램, 런타임 다운로드, 콘솔 창이 없습니다.
- **낮은 유휴 부하** — 네이티브 메시지 루프, 더티 사각형 합성, 레이어 캐시, 이벤트 기반 깨우기로 폴링을 피합니다.

## 기본 단축키

| 단축키 | 동작 |
| --- | --- |
| `F1` | 영역 캡처 |
| `Shift+F1` | 커서가 있는 화면 저장 |
| `F3` | 클립보드 이미지/텍스트 핀. 캡처 중에는 선택 영역 핀 |
| `Shift+F3` | 모든 핀 표시/숨기기 |
| `Enter` / `Ctrl+Enter` | 현재 선택 영역 복사 후 주석 종료 |
| `Ctrl+C` | 현재 선택 영역 복사 |
| `Ctrl+S` | 현재 선택 영역 저장 |
| `Ctrl+T` | 현재 선택 영역 핀 |
| `Ctrl+Z` / `Ctrl+Y` | 실행 취소 / 다시 실행 |
| `Space` | 핀 편집 |
| `Esc` | 현재 작업 취소 또는 닫기 |

단축키는 트레이 메뉴의 **환경 설정 → 단축키**에서 변경할 수 있습니다.

## 다운로드

| 파일 | 설명 |
| --- | --- |
| `katie.exe` | 단일 파일 포터블 실행 파일 |
| `katie-portable.zip` | 포터블 묶음: `katie.exe`, `README.md`, `config.example.ini` |

- GitHub Releases: <https://github.com/hackerjackL/katie/releases>
- AtomGit Releases(중국 내 미러): <https://atomgit.com/lhwLHWjackL/katie/releases>

압축을 풀면 바로 실행됩니다. 설치가 필요 없습니다. 설정은 기본적으로 `%APPDATA%\KaTie\katie.ini`에 저장되며 바탕 화면에 파일을 남기지 않습니다. 완전한 포터블로 쓰려면 `config.example.ini`를 `katie.ini`로 복사해 실행 파일 옆에 두세요(그 파일이 우선 사용됩니다). 설정과 도구 상태는 모아 두었다가 환경 설정을 닫거나 KaTie를 종료할 때 한 번만 기록합니다.

## 자동 업데이트

KaTie는 백그라운드에서 새 릴리스를 확인하고(시작 15초 후 1회, 이후 하루 1회) 새 버전이 있으면 트레이 알림을 표시합니다. 업데이트 과정:

1. GitHub Releases에서 최신 안정 태그를 읽습니다. 실패하면 AtomGit Releases API에 문의합니다.
2. 같은 소스에서 해당 태그의 릴리스 메타데이터를 가져옵니다.
3. `katie.exe`를 다운로드하고 메타데이터의 크기와 SHA-256을 검증합니다.
4. 실행 중인 실행 파일을 원자적으로 교체하고 KaTie를 다시 시작합니다.

```powershell
.\katie.exe update --json                        # 확인 (GitHub 우선, AtomGit 전환)
.\katie.exe update --source github --json        # GitHub 강제
.\katie.exe update --source atomgit --json       # AtomGit 강제
.\katie.exe update --install --json              # 다운로드, 검증, 설치
```

테스트용으로 환경 변수 `KATIE_UPDATE_FORCE_ATOMGIT=1`을 설정해 AtomGit을 강제할 수 있습니다. `katie status --json`은 `update.auto`와 대기 중인 `update.available` 태그도 반환합니다.

## 포터블 빌드

Zig 0.17.1이 필요합니다.

```powershell
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

산출물:

- `zig-out\bin\katie.exe` — 단일 파일 포터블 실행 파일
- 저장소 루트의 `katie.exe` — 포터블 스크립트가 동기화한 복사본

패키징 스크립트를 실행하면:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
```

다음도 생성됩니다:

- `dist\katie-portable.zip`
- `dist\katie-portable\katie.exe`
- `dist\katie-portable\README.md`
- `dist\katie-portable\config.example.ini`

## 테스트와 CI

```powershell
zig fmt --check build.zig build.zig.zon src scripts
zig build test -Dedition=portable_extreme
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

GitHub Actions의 Windows 러너에서 포맷 검사, 업스트림과 KaTie 단위 테스트, 릴리스 빌드, 포터블 패키징을 실행하고 `katie-portable.zip`을 업로드합니다.

실제 단축키 스모크 테스트(임시로 F1을 등록하므로 다른 KaTie 인스턴스를 먼저 종료하세요):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\smoke-hotkey.ps1
```

캡처 벤치마크(기본 DXGI, `-Backend gdi`로 비교):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\benchmark.ps1 -Runs 10 -Warmup 2
```

![KaTie 캡처 성능](assets/katie-performance-light-en.svg)

CLI 자체 점검:

```powershell
.\zig-out\bin\katie.exe capture --full --out .\dist\katie-selftest.png
.\zig-out\bin\katie.exe version
.\zig-out\bin\katie.exe status --json
.\zig-out\bin\katie.exe quit
```

## 프로젝트 구조

```text
src/
├── main.zig                 # 공유 코어 C ABI
├── core/                    # 설정, 단축키, CLI, INI, 이벤트, 업데이트 상태
├── capture/                 # 캡처 세션, 선택, 돋보기, 핀, 기록
├── editor/                  # 주석 도형, 기록, 텍스트, 도구
├── graphics/                # CPU/SIMD 픽셀, 그리기, 변환, PNG
├── ui/                      # 자체 그리기 도구 모음, 속성 막대, 환경 설정, 아이콘
├── platform/windows/        # Win32 호스트, DXGI/GDI/WGC, 클립보드, 핀, 업데이터
└── record/                  # 화면 녹화와 GIF
```

## 디자인 참고

- [Snipaste](https://snipaste.com/) — F1/F3 워크플로, 핀 상호작용, 캡처 도구 모음 배치.
- [sniplite](https://github.com/MrTangLuyao/sniplite) — KaTie의 직접 코드베이스(MIT).
- [ksnip](https://github.com/ksnip/ksnip) — 주석 도구 모음과 동작 구성.
- [Snow Shot](https://github.com/mg-chao/snow-shot) — 플로팅 도구 패널, 강조 색상, 선택 도구.

## 작성자

lhwLHWjackL이 유지 관리 — [AtomGit](https://atomgit.com/lhwLHWjackL) · [GitHub](https://github.com/hackerjackL) · <1832259@aliyun.com>

## 라이선스

KaTie는 sniplite의 [MIT License](../LICENSE)를 계승합니다. 업스트림 저작권과 수정 사항은 [NOTICE.md](../NOTICE.md)를 참고하세요.

KaTie 로고, 아이콘, 브랜드 아트는 모두 KaTie가 직접 디자인한 독자적인 창작물입니다([NOTICE.md](../NOTICE.md)).
