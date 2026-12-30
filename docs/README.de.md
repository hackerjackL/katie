<div align="center">

<img src="assets/katie-logo-light.svg" width="100%" alt="KaTie Logo – heller Geek-Stil">

# KaTie

**Aufnehmen, anheften, annotieren — ein natives, leichtgewichtiges und portables Screenshot-Werkzeug für Windows.**

[English](../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

[![Neueste Version](https://img.shields.io/github/v/release/hackerjackL/katie?style=flat-square&color=2563EB&label=Version)](https://github.com/hackerjackL/katie/releases)
[![AtomGit-Spiegel](https://img.shields.io/badge/AtomGit-Spiegel-0891B2?style=flat-square)](https://atomgit.com/lhwLHWjackL/katie)
[![System](https://img.shields.io/badge/Windows%2010%20%2F%2011-x64-7C3AED?style=flat-square)](https://github.com/hackerjackL/katie/releases)
[![Lizenz](https://img.shields.io/badge/Lizenz-MIT-059669?style=flat-square)](../LICENSE)

</div>

KaTie basiert auf der MIT-lizenzierten nativen Codebasis [sniplite](https://github.com/MrTangLuyao/sniplite). Es übernimmt die leistungsstarke Windows-Aufnahmepipeline, die selbst gezeichnete Oberfläche, die angehefteten Fenster und die Annotations-Engine und ergänzt KaTie-Branding, eigene Workflow-Standards, portable Releases und eine automatische Aktualisierung mit zwei Quellen (GitHub / AtomGit).

## Funktionen

- **Bereichsaufnahme** — `F1`; Erkennung von Fenstern und Steuerelementen, Größenänderung in acht Richtungen, Drehung der Auswahl und pixelgenaues Verschieben.
- **Lupe und Farbpipette** — 4×-Lupe mit Live-Koordinaten und HEX/RGB-Werten; ein Klick kopiert die Farbe.
- **Annotationen** — Rechteck, Ellipse, Linie, Pfeil, Stift, Marker, Mosaik, Text, Nummerierung, Spotlight, Linse und mehr.
- **Angeheftete Bilder** — `F3` heftet Bilder oder Unicode-Text aus der Zwischenablage an; Zoomen, Drehen, Deckkraft, Klick-Durchlass und erneutes Bearbeiten.
- **Verlauf** — Aufnahmen und geschlossene angeheftete Bilder teilen sich einen begrenzten Verlauf zur schnellen Wiederherstellung.
- **Visuelle Tastenkürzel** — Kürzel direkt in den Einstellungen aufnehmen, mit Konflikterkennung und transaktionalen Änderungen.
- **Unicode überall** — Chinesisch, Emoji, kombinierende Zeichen und IME-Text werden durchgängig als UTF-8 verarbeitet.
- **Befehlszeile** — skriptgesteuerte Aufnahme, Anheften, Farbwahl, Export und Bearbeitung.

## Was KaTie zusätzlich bietet

- **Original automatisch kopieren** — die unbearbeitete Aufnahme landet vor dem Annotieren in der Zwischenablage; ein Abbruch mit `Esc` hinterlässt also ein nutzbares Bild. Abschaltbar unter Einstellungen → Aufnahme.
- **Intelligentes Einrasten angehefteter Bilder** — beim Ziehen rastet ein Bild an Arbeitsbereichskanten und Mittellinien sowie an Kanten und Mitten anderer angehefteter Bilder ein; `Alt` umgeht das Einrasten.
- **Positionssperre** — Rechtsklick auf ein angeheftetes Bild sperrt oder entsperrt seine Position; gesperrte Bilder ignorieren Ziehen, Größenänderung und Pfeiltasten.
- **Standard-Deckkraft** — legt unter Einstellungen → Anheften fest, mit welcher Deckkraft neue angeheftete Bilder starten.
- **Ein-Tasten-Werkzeugaliase** — `R` Rechteck, `E` Ellipse, `L` Linie, `P` Stift, `M` Mosaik, `T` Text; `W/A/S/D` bleiben zum Feinverschieben erhalten.
- **Workflow im Snipaste-Stil** — `F1` Aufnahme, `F3` Anheften aus dem Overlay, `Enter`/`Strg+Enter` Kopieren, `Esc` Abbrechen.
- **Automatische Release-Aktualisierung** — prüft zuerst GitHub Releases und fällt auf AtomGit Releases zurück, wenn GitHub nicht erreichbar ist. Downloads werden per SHA-256 geprüft; die portable Version ersetzt `katie.exe` direkt und startet neu. Abschaltbar mit `auto_update=0` in `katie.ini` oder in den Einstellungen.
- **Minimalistische native Oberfläche** — nutzt die selbst gezeichnete Werkzeugleiste, Eigenschaftsleiste, Auswahlgriffe und Lupe von sniplite; kein Electron, WebView oder egui.
- **Portable zuerst** — das `portable_extreme`-Release ist eine einzelne ausführbare Datei von wenigen hundert KiB, ohne Installer, ohne Laufzeit-Downloads und ohne Konsolenfenster.
- **Geringe Leerlaufkosten** — native Nachrichtenschleife, Dirty-Rectangle-Komposition, zwischengespeicherte Ebenen und ereignisgesteuertes Aufwachen statt Polling.

## Standard-Tastenkürzel

| Tastenkürzel | Aktion |
| --- | --- |
| `F1` | Bereichsaufnahme |
| `Shift+F1` | Bildschirm unter dem Cursor speichern |
| `F3` | Bild/Text aus der Zwischenablage anheften; in der Aufnahme die Auswahl anheften |
| `Shift+F3` | Alle angehefteten Bilder ein-/ausblenden |
| `Enter` / `Strg+Enter` | Aktuelle Auswahl kopieren und Annotation beenden |
| `Strg+C` | Aktuelle Auswahl kopieren |
| `Strg+S` | Aktuelle Auswahl speichern |
| `Strg+T` | Aktuelle Auswahl anheften |
| `Strg+Z` / `Strg+Y` | Rückgängig / Wiederholen |
| `Leertaste` | Angeheftetes Bild bearbeiten |
| `Esc` | Aktuelle Aktion abbrechen oder schließen |

Tastenkürzel lassen sich im Taskleistenmenü unter **Einstellungen → Tastenkürzel** ändern.

## Download

| Datei | Beschreibung |
| --- | --- |
| `katie.exe` | Einzelne portable ausführbare Datei |
| `katie-portable.zip` | Portables Paket: `katie.exe`, `README.md`, `config.example.ini` |

- GitHub Releases: <https://github.com/hackerjackL/katie/releases>
- AtomGit Releases (Spiegel für China): <https://atomgit.com/lhwLHWjackL/katie/releases>

Entpacken und starten — keine Installation nötig. Einstellungen liegen in `%APPDATA%\KaTie\katie.ini` und hinterlassen keine Datei auf dem Desktop; legen Sie eine `katie.ini` neben die ausführbare Datei (z. B. aus `config.example.ini`), um vollständig portabel zu arbeiten. Einstellungs- und Werkzeugänderungen werden gesammelt und erst beim Schließen der Einstellungen oder beim Beenden von KaTie einmalig geschrieben.

## Automatische Aktualisierung

KaTie sucht im Hintergrund nach einer neueren Version (15 Sekunden nach dem Start, danach einmal täglich) und zeigt bei Bedarf eine Taskleistenbenachrichtigung. Der Aktualisierer:

1. Liest das neueste stabile Tag von GitHub Releases; schlägt das fehl, fragt er die AtomGit-Releases-API ab.
2. Lädt die Release-Metadaten für genau dieses Tag aus derselben Quelle.
3. Lädt `katie.exe` herunter und prüft Größe und SHA-256-Prüfsumme aus den Metadaten.
4. Ersetzt die laufende ausführbare Datei atomar und startet KaTie neu.

```powershell
.\katie.exe update --json                        # prüfen (GitHub zuerst, AtomGit als Rückfall)
.\katie.exe update --source github --json        # GitHub erzwingen
.\katie.exe update --source atomgit --json       # AtomGit erzwingen
.\katie.exe update --install --json              # herunterladen, prüfen, installieren
```

Mit `KATIE_UPDATE_FORCE_ATOMGIT=1` lässt sich der AtomGit-Pfad zum Testen erzwingen. `katie status --json` meldet außerdem `update.auto` und das ausstehende Tag `update.available`.

## Portable Version bauen

Erfordert Zig 0.17.1.

```powershell
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

Ergebnisse:

- `zig-out\bin\katie.exe` — einzelne portable ausführbare Datei
- `katie.exe` im Repository-Stamm — vom Portabel-Skript synchronisierte Kopie

Oder das Paketierungsskript ausführen:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
```

Es erzeugt zusätzlich:

- `dist\katie-portable.zip`
- `dist\katie-portable\katie.exe`
- `dist\katie-portable\README.md`
- `dist\katie-portable\config.example.ini`

## Tests und CI

```powershell
zig fmt --check build.zig build.zig.zon src scripts
zig build test -Dedition=portable_extreme
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

GitHub Actions führt auf einem Windows-Runner Formatprüfung, die Unit-Tests von Upstream und KaTie, den Release-Build und die portable Paketierung aus und lädt `katie-portable.zip` hoch.

Rauchtest echter Tastenkürzel (registriert vorübergehend `F1` — schließen Sie zuerst andere KaTie-Instanzen):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\smoke-hotkey.ps1
```

Aufnahme-Benchmark (standardmäßig DXGI; `-Backend gdi` zum Vergleichen):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\benchmark.ps1 -Runs 10 -Warmup 2
```

![KaTie Aufnahmeleistung](assets/katie-performance-light-en.svg)

Selbsttest über die Befehlszeile:

```powershell
.\zig-out\bin\katie.exe capture --full --out .\dist\katie-selftest.png
.\zig-out\bin\katie.exe version
.\zig-out\bin\katie.exe status --json
.\zig-out\bin\katie.exe quit
```

## Projektstruktur

```text
src/
├── main.zig                 # gemeinsame C-ABI des Kerns
├── core/                    # Konfiguration, Tastenkürzel, CLI, INI, Ereignisse, Updates
├── capture/                 # Aufnahmesitzung, Auswahl, Lupe, angeheftete Bilder, Verlauf
├── editor/                  # Annotationsformen, Verlauf, Text, Werkzeuge
├── graphics/                # CPU/SIMD-Pixel, Zeichnen, Transformationen, PNG
├── ui/                      # Werkzeugleiste, Eigenschaftsleiste, Einstellungen, Symbole
├── platform/windows/        # Win32-Host, DXGI/GDI/WGC, Zwischenablage, Anheften, Updater
└── record/                  # Bildschirmaufnahme und GIF
```

## Design-Referenzen

- [Snipaste](https://snipaste.com/) — F1/F3-Workflow, Interaktion mit angehefteten Bildern und Aufnahmeleiste.
- [sniplite](https://github.com/MrTangLuyao/sniplite) — direkte Codebasis von KaTie, MIT-Lizenz.
- [ksnip](https://github.com/ksnip/ksnip) — Annotationsleiste und Aktionsorganisation.
- [Snow Shot](https://github.com/mg-chao/snow-shot) — schwebendes Werkzeugpanel, Akzentfarben und Auswahlwerkzeuge.

## Autor

Gepflegt von lhwLHWjackL — [AtomGit](https://atomgit.com/lhwLHWjackL) · [GitHub](https://github.com/hackerjackL) · <1832259@aliyun.com>

## Lizenz

KaTie übernimmt die [MIT-Lizenz](../LICENSE) von sniplite. Urheberrechts- und Änderungshinweise stehen in [NOTICE.md](../NOTICE.md).

Logo, Symbol und Markenbilder von KaTie sind originale KaTie-Entwürfe (siehe [NOTICE.md](../NOTICE.md)).
