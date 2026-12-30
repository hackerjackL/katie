# KaTie 0.3.0 — New geek look and release-based auto-update

> Snap, pin and annotate. A native, lightweight, portable screenshot tool for Windows.

[简体中文](release-v0.3.0.zh-CN.md)

## Highlights

- **New light geek-style logo**: light grid background, dark ink outline and blue/cyan/lime/magenta/violet accents; a geometric K with a pin dot. The application icon (`res/katie.ico`), README and icon assets were updated to match.
- **Release-based auto-update**:
  - Checks GitHub Releases (`hackerjackL/katie`) first for the latest stable tag.
  - Falls back to AtomGit Releases (`lhwLHWjackL/katie`) automatically when GitHub is unreachable or returns an unexpected result, for users on mainland China networks.
  - Fetches release metadata for that exact tag from the same source and verifies the asset size and SHA-256 digest before installing.
  - Portable update: downloads `katie.exe` next to the running executable, swaps it in atomically, restarts KaTie and removes the `.old` file.
  - Installed update: keeps the original silent setup flow.
  - Automatic checks are on by default for all portable editions and can be disabled in Preferences or with `auto_update=0` in `katie.ini`.
  - Fixed a configuration-key availability bug that exposed OCR and recording keys in the portable edition once update was enabled.
- Version numbers now use three components (`0.3.0`) to match release tags.

## Download

- `katie-portable.zip` — unzip and run; contains `katie.exe`, `README.md`, `config.example.ini`
- `katie.exe` — single-file portable executable

## Upgrading

- Automatic: run an older build and use Check for updates from Preferences, or run `katie.exe update --install`.
- Manual: replace the old `katie.exe` with the new one; `katie.ini` stays untouched.

## Verified

- All 68 Zig unit tests pass (including AtomGit tag prefixes, latest-release JSON parsing and asset validation)
- GitHub-first update check and install verified
- `KATIE_UPDATE_FORCE_ATOMGIT=1` AtomGit fallback check and install verified
- Portable replacement upgrades the reported version to `0.3.0`

## License

KaTie inherits sniplite's MIT License. Upstream copyright and modification notes are in `NOTICE.md`.
