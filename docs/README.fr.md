<div align="center">

<img src="assets/katie-logo-light.svg" width="100%" alt="Logo KaTie clair et geek">

# KaTie

**Capturez, épinglez et annotez — un outil de capture d'écran natif, léger et portable pour Windows.**

[English](../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

[![Dernière version](https://img.shields.io/github/v/release/hackerjackL/katie?style=flat-square&color=2563EB&label=Version)](https://github.com/hackerjackL/katie/releases)
[![Miroir AtomGit](https://img.shields.io/badge/AtomGit-miroir-0891B2?style=flat-square)](https://atomgit.com/lhwLHWjackL/katie)
[![Système](https://img.shields.io/badge/Windows%2010%20%2F%2011-x64-7C3AED?style=flat-square)](https://github.com/hackerjackL/katie/releases)
[![Licence](https://img.shields.io/badge/License-MIT-059669?style=flat-square)](../LICENSE)

</div>

KaTie est construit sur la base de code native [sniplite](https://github.com/MrTangLuyao/sniplite), sous licence MIT. Il conserve le pipeline de capture Windows haute performance, l'interface dessinée maison, les fenêtres épinglées et le moteur d'annotation, et ajoute l'identité KaTie, ses propres réglages de flux de travail, des versions portables et une mise à jour automatique à double source GitHub / AtomGit.

## Fonctionnalités

- **Capture de zone** — `F1` ; détection des fenêtres et contrôles, redimensionnement dans les 8 directions, rotation de la sélection et ajustement au pixel près.
- **Loupe et pipette** — loupe 4× avec coordonnées et valeurs HEX/RGB en direct ; un clic copie la couleur.
- **Annotations** — rectangle, ellipse, ligne, flèche, stylo, marqueur, mosaïque, texte, numérotation, projecteur, loupe et plus.
- **Épingles** — `F3` épingle une image ou un texte Unicode du presse-papiers ; zoom, rotation, opacité, clic traversant et réédition.
- **Historique** — les captures et les épingles fermées partagent un historique borné pour une restauration rapide.
- **Raccourcis visuels** — enregistrez les raccourcis directement dans les Préférences, avec détection des conflits et mises à jour transactionnelles.
- **Unicode partout** — chinois, emoji, caractères combinés et texte IME sont traités en UTF-8 de bout en bout.
- **Ligne de commande** — capture, épinglage, pipette, export et édition scriptés.

## Ce que KaTie ajoute

- **Copie automatique de l'original** — la capture non annotée part dans le presse-papiers avant l'annotation ; annuler l'éditeur avec `Esc` laisse donc une capture utilisable. Désactivable dans Préférences → Capture.
- **Aimantation intelligente des épingles** — en déplaçant une épingle, elle s'aligne sur les bords et axes de la zone de travail ainsi que sur les bords et centres des autres épingles ; maintenez `Alt` pour désactiver.
- **Verrouillage de position** — clic droit sur une épingle pour verrouiller ou déverrouiller sa position ; une épingle verrouillée ignore le glissement, le redimensionnement et les flèches.
- **Opacité par défaut des épingles** — choisissez l'opacité des nouvelles épingles dans Préférences → Épingle.
- **Alias d'outils à touche unique** — `R` rectangle, `E` ellipse, `L` ligne, `P` stylo, `M` mosaïque, `T` texte ; `W/A/S/D` restent disponibles pour le déplacement fin.
- **Flux de travail façon Snipaste** — `F1` capture, `F3` épingle depuis la superposition, `Entrée`/`Ctrl+Entrée` copie, `Esc` annule.
- **Mise à jour automatique par release** — vérifie d'abord GitHub Releases puis bascule sur AtomGit Releases si GitHub est injoignable. Les téléchargements sont vérifiés par SHA-256 ; la version portable remplace `katie.exe` sur place et redémarre. Désactivable avec `auto_update=0` dans `katie.ini` ou dans les Préférences.
- **Interface native minimaliste** — réutilise la barre d'outils, la barre de propriétés, les poignées de sélection et la loupe dessinées par sniplite ; ni Electron, ni WebView, ni egui.
- **Portable d'abord** — la version `portable_extreme` est un exécutable unique de quelques centaines de Kio, sans installateur, sans téléchargement au démarrage et sans fenêtre de console.
- **Faible coût au repos** — boucle de messages native, composition par rectangles sales, calques en cache et réveils événementiels au lieu d'interrogations répétées.

## Raccourcis par défaut

| Raccourci | Action |
| --- | --- |
| `F1` | Capture de zone |
| `Shift+F1` | Enregistrer l'écran sous le curseur |
| `F3` | Épingler l'image/le texte du presse-papiers ; épingler la sélection depuis la capture |
| `Shift+F3` | Afficher/masquer toutes les épingles |
| `Entrée` / `Ctrl+Entrée` | Copier la sélection et terminer l'annotation |
| `Ctrl+C` | Copier la sélection |
| `Ctrl+S` | Enregistrer la sélection |
| `Ctrl+T` | Épingler la sélection |
| `Ctrl+Z` / `Ctrl+Y` | Annuler / rétablir |
| `Espace` | Modifier une épingle |
| `Esc` | Annuler ou fermer l'action en cours |

Les raccourcis se modifient dans **Préférences → Raccourcis** depuis le menu de la zone de notification.

## Téléchargement

| Fichier | Description |
| --- | --- |
| `katie.exe` | Exécutable portable unique |
| `katie-portable.zip` | Paquet portable : `katie.exe`, `README.md`, `config.example.ini` |

- GitHub Releases : <https://github.com/hackerjackL/katie/releases>
- AtomGit Releases (miroir pour la Chine) : <https://atomgit.com/lhwLHWjackL/katie/releases>

Décompressez et lancez — aucune installation. Les réglages sont stockés dans `%APPDATA%\KaTie\katie.ini`, sans laisser de fichier sur le bureau ; placez un `katie.ini` à côté de l'exécutable (par exemple copié depuis `config.example.ini`) pour un mode entièrement portable. Les modifications de préférences et d'outils sont regroupées et écrites une seule fois à la fermeture des Préférences ou à la sortie de KaTie.

## Mise à jour automatique

KaTie cherche une nouvelle version en arrière-plan (15 secondes après le démarrage, puis une fois par jour) et affiche une notification dans la zone de notification. Le programme de mise à jour :

1. Lit le dernier tag stable depuis GitHub Releases ; en cas d'échec, interroge l'API AtomGit Releases.
2. Récupère les métadonnées de cette release depuis la même source.
3. Télécharge `katie.exe` et vérifie sa taille et son empreinte SHA-256.
4. Remplace atomiquement l'exécutable en cours puis redémarre KaTie.

```powershell
.\katie.exe update --json                        # vérifier (GitHub puis AtomGit)
.\katie.exe update --source github --json        # forcer GitHub
.\katie.exe update --source atomgit --json       # forcer AtomGit
.\katie.exe update --install --json              # télécharger, vérifier et installer
```

Définissez `KATIE_UPDATE_FORCE_ATOMGIT=1` pour forcer AtomGit en test. `katie status --json` indique aussi `update.auto` et le tag en attente `update.available`.

## Compiler la version portable

Nécessite Zig 0.17.1.

```powershell
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

Résultats :

- `zig-out\bin\katie.exe` — exécutable portable unique
- `katie.exe` à la racine du dépôt — copie synchronisée par le script portable

Ou lancez le script de paquetage :

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
```

Il produit aussi :

- `dist\katie-portable.zip`
- `dist\katie-portable\katie.exe`
- `dist\katie-portable\README.md`
- `dist\katie-portable\config.example.ini`

## Tests et CI

```powershell
zig fmt --check build.zig build.zig.zon src scripts
zig build test -Dedition=portable_extreme
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

GitHub Actions exécute sur un runner Windows la vérification de format, les tests unitaires amont et KaTie, la compilation release et le paquetage portable, puis téléverse `katie-portable.zip`.

Test de fumée des raccourcis réels (enregistre temporairement `F1` — fermez d'abord les autres instances de KaTie) :

```powershell
powershell -ExecutionPolicy Bypass -File scripts\smoke-hotkey.ps1
```

Benchmark de capture (DXGI par défaut ; ajoutez `-Backend gdi` pour comparer) :

```powershell
powershell -ExecutionPolicy Bypass -File scripts\benchmark.ps1 -Runs 10 -Warmup 2
```

![Performance de capture KaTie](assets/katie-performance-light-en.svg)

Auto-vérification en ligne de commande :

```powershell
.\zig-out\bin\katie.exe capture --full --out .\dist\katie-selftest.png
.\zig-out\bin\katie.exe version
.\zig-out\bin\katie.exe status --json
.\zig-out\bin\katie.exe quit
```

## Structure du projet

```text
src/
├── main.zig                 # ABI C du cœur partagé
├── core/                    # configuration, raccourcis, CLI, INI, événements, mises à jour
├── capture/                 # session de capture, sélection, loupe, épingles, historique
├── editor/                  # formes d'annotation, historique, texte, outils
├── graphics/                # pixels CPU/SIMD, dessin, transformations, PNG
├── ui/                      # barre d'outils, barre de propriétés, préférences, icônes
├── platform/windows/        # hôte Win32, DXGI/GDI/WGC, presse-papiers, épingles, mises à jour
└── record/                  # enregistrement d'écran et GIF
```

## Références de conception

- [Snipaste](https://snipaste.com/) — flux F1/F3, interaction des épingles et disposition de la barre d'outils.
- [sniplite](https://github.com/MrTangLuyao/sniplite) — base de code directe de KaTie, licence MIT.
- [ksnip](https://github.com/ksnip/ksnip) — barre d'outils d'annotation et organisation des actions.
- [Snow Shot](https://github.com/mg-chao/snow-shot) — panneau d'outils flottant, couleurs d'accent et outils de sélection.

## Auteur

Maintenu par lhwLHWjackL — [AtomGit](https://atomgit.com/lhwLHWjackL) · [GitHub](https://github.com/hackerjackL) · <1832259@aliyun.com>

## Licence

KaTie hérite de la [licence MIT](../LICENSE) de sniplite. Les mentions de copyright amont et les modifications figurent dans [NOTICE.md](../NOTICE.md).

Le logo, l'icône et les visuels de marque KaTie sont des créations originales de KaTie (voir [NOTICE.md](../NOTICE.md)).
