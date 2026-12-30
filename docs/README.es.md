<div align="center">

<img src="assets/katie-logo-light.svg" width="100%" alt="Logotipo de KaTie, estilo geek claro">

# KaTie

**Captura, fija y anota — una herramienta de captura de pantalla nativa, ligera y portátil para Windows.**

[English](../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

[![Última versión](https://img.shields.io/github/v/release/hackerjackL/katie?style=flat-square&color=2563EB&label=Versi%C3%B3n)](https://github.com/hackerjackL/katie/releases)
[![Espejo en AtomGit](https://img.shields.io/badge/AtomGit-espejo-0891B2?style=flat-square)](https://atomgit.com/lhwLHWjackL/katie)
[![Sistema](https://img.shields.io/badge/Windows%2010%20%2F%2011-x64-7C3AED?style=flat-square)](https://github.com/hackerjackL/katie/releases)
[![Licencia](https://img.shields.io/badge/Licencia-MIT-059669?style=flat-square)](../LICENSE)

</div>

KaTie se basa en la base de código nativa [sniplite](https://github.com/MrTangLuyao/sniplite), con licencia MIT. Conserva el canal de captura de Windows de alto rendimiento, la interfaz dibujada a mano, las ventanas fijadas y el motor de anotación, y añade la identidad de KaTie, sus propios valores de flujo de trabajo, versiones portátiles y actualización automática con doble origen GitHub / AtomGit.

## Funciones

- **Captura de región** — `F1`; detección de ventanas y controles, redimensionado en ocho direcciones, rotación de la selección y ajuste al píxel.
- **Lupa y cuentagotas** — lupa de 4× con coordenadas y valores HEX/RGB en directo; un clic copia el color.
- **Anotaciones** — rectángulo, elipse, línea, flecha, lápiz, marcador, mosaico, texto, numeración, foco, lente y más.
- **Fijados** — `F3` fija una imagen o texto Unicode del portapapeles; zoom, rotación, opacidad, clic a través y reedición.
- **Historial** — las capturas y los fijados cerrados comparten un historial acotado para restaurarlos rápido.
- **Atajos visuales** — graba atajos directamente en Preferencias, con detección de conflictos y actualizaciones transaccionales.
- **Unicode en todo** — chino, emoji, caracteres combinados y texto IME se procesan como UTF-8 de principio a fin.
- **Línea de comandos** — captura, fijado, cuentagotas, exportación y edición mediante scripts.

## Lo que añade KaTie

- **Copia automática del original** — la captura sin anotar va al portapapeles antes de anotar, así que cancelar con `Esc` deja una captura útil. Se puede desactivar en Preferencias → Captura.
- **Ajuste inteligente de fijados** — al arrastrar un fijado se alinea a los bordes y ejes del área de trabajo y a los bordes y centros de otros fijados; mantén `Alt` para desactivarlo.
- **Bloqueo de posición** — clic derecho en un fijado para bloquear o desbloquear su posición; un fijado bloqueado ignora arrastre, redimensionado y flechas.
- **Opacidad predeterminada de fijados** — elige la opacidad de los nuevos fijados en Preferencias → Fijado.
- **Alias de herramientas de una tecla** — `R` rectángulo, `E` elipse, `L` línea, `P` lápiz, `M` mosaico, `T` texto; `W/A/S/D` siguen disponibles para mover con precisión.
- **Flujo estilo Snipaste** — `F1` captura, `F3` fija desde la superposición, `Intro`/`Ctrl+Intro` copia, `Esc` cancela.
- **Actualización automática por release** — consulta primero GitHub Releases y recurre a AtomGit Releases si GitHub no responde. Las descargas se verifican con SHA-256; la versión portátil reemplaza `katie.exe` en el sitio y se reinicia. Se desactiva con `auto_update=0` en `katie.ini` o en Preferencias.
- **Interfaz nativa minimalista** — reutiliza la barra de herramientas, la barra de propiedades, los tiradores de selección y la lupa dibujados por sniplite; sin Electron, WebView ni egui.
- **Portátil ante todo** — la versión `portable_extreme` es un único ejecutable de unos cientos de KiB, sin instalador, sin descargas en tiempo de ejecución y sin ventana de consola.
- **Bajo coste en reposo** — bucle de mensajes nativo, composición por rectángulos sucios, capas en caché y reactivación por eventos en lugar de sondeos.

## Atajos predeterminados

| Atajo | Acción |
| --- | --- |
| `F1` | Captura de región |
| `Shift+F1` | Guardar la pantalla bajo el cursor |
| `F3` | Fijar imagen/texto del portapapeles; fijar la selección desde la captura |
| `Shift+F3` | Mostrar/ocultar todos los fijados |
| `Intro` / `Ctrl+Intro` | Copiar la selección y terminar de anotar |
| `Ctrl+C` | Copiar la selección actual |
| `Ctrl+S` | Guardar la selección actual |
| `Ctrl+T` | Fijar la selección actual |
| `Ctrl+Z` / `Ctrl+Y` | Deshacer / rehacer |
| `Espacio` | Editar un fijado |
| `Esc` | Cancelar o cerrar la acción actual |

Los atajos se cambian en **Preferencias → Atajos** desde el menú de la bandeja.

## Descarga

| Archivo | Descripción |
| --- | --- |
| `katie.exe` | Ejecutable portátil de un solo archivo |
| `katie-portable.zip` | Paquete portátil: `katie.exe`, `README.md`, `config.example.ini` |

- GitHub Releases: <https://github.com/hackerjackL/katie/releases>
- AtomGit Releases (espejo para China): <https://atomgit.com/lhwLHWjackL/katie/releases>

Descomprime y ejecuta — no hace falta instalar nada. Los ajustes se guardan en `%APPDATA%\KaTie\katie.ini`, sin dejar archivos en el escritorio; coloca un `katie.ini` junto al ejecutable (por ejemplo copiado de `config.example.ini`) para un modo totalmente portátil. Los cambios de preferencias y herramientas se agrupan y se escriben una sola vez al cerrar Preferencias o al salir de KaTie.

## Actualización automática

KaTie busca una versión más reciente en segundo plano (15 segundos tras el inicio y luego una vez al día) y muestra una notificación en la bandeja. El actualizador:

1. Lee la última etiqueta estable de GitHub Releases; si falla, consulta la API de AtomGit Releases.
2. Obtiene los metadatos de esa etiqueta desde la misma fuente.
3. Descarga `katie.exe` y verifica el tamaño y el resumen SHA-256 de los metadatos.
4. Reemplaza de forma atómica el ejecutable en ejecución y reinicia KaTie.

```powershell
.\katie.exe update --json                        # comprobar (GitHub primero, AtomGit si falla)
.\katie.exe update --source github --json        # forzar GitHub
.\katie.exe update --source atomgit --json       # forzar AtomGit
.\katie.exe update --install --json              # descargar, verificar e instalar
```

Define `KATIE_UPDATE_FORCE_ATOMGIT=1` para forzar AtomGit en pruebas. `katie status --json` también informa de `update.auto` y de la etiqueta pendiente `update.available`.

## Compilar la versión portátil

Requiere Zig 0.17.1.

```powershell
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

Resultados:

- `zig-out\bin\katie.exe` — ejecutable portátil de un solo archivo
- `katie.exe` en la raíz del repositorio — copia sincronizada por el script portátil

O ejecuta el script de empaquetado:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
```

También genera:

- `dist\katie-portable.zip`
- `dist\katie-portable\katie.exe`
- `dist\katie-portable\README.md`
- `dist\katie-portable\config.example.ini`

## Pruebas y CI

```powershell
zig fmt --check build.zig build.zig.zon src scripts
zig build test -Dedition=portable_extreme
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

GitHub Actions ejecuta en un runner de Windows la comprobación de formato, las pruebas unitarias de upstream y de KaTie, la compilación release y el empaquetado portátil, y sube `katie-portable.zip`.

Prueba de humo con atajos reales (registra `F1` temporalmente — cierra antes otras instancias de KaTie):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\smoke-hotkey.ps1
```

Benchmark de captura (DXGI por defecto; añade `-Backend gdi` para comparar):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\benchmark.ps1 -Runs 10 -Warmup 2
```

![Rendimiento de captura de KaTie](assets/katie-performance-light-en.svg)

Autocomprobación por línea de comandos:

```powershell
.\zig-out\bin\katie.exe capture --full --out .\dist\katie-selftest.png
.\zig-out\bin\katie.exe version
.\zig-out\bin\katie.exe status --json
.\zig-out\bin\katie.exe quit
```

## Estructura del proyecto

```text
src/
├── main.zig                 # ABI C del núcleo compartido
├── core/                    # configuración, atajos, CLI, INI, eventos, actualización
├── capture/                 # sesión de captura, selección, lupa, fijados, historial
├── editor/                  # formas de anotación, historial, texto, herramientas
├── graphics/                # píxeles CPU/SIMD, dibujo, transformaciones, PNG
├── ui/                      # barra de herramientas, barra de propiedades, preferencias, iconos
├── platform/windows/        # anfitrión Win32, DXGI/GDI/WGC, portapapeles, fijados, actualizador
└── record/                  # grabación de pantalla y GIF
```

## Referencias de diseño

- [Snipaste](https://snipaste.com/) — flujo F1/F3, interacción con fijados y diseño de la barra de captura.
- [sniplite](https://github.com/MrTangLuyao/sniplite) — base de código directa de KaTie, licencia MIT.
- [ksnip](https://github.com/ksnip/ksnip) — barra de anotación y organización de acciones.
- [Snow Shot](https://github.com/mg-chao/snow-shot) — panel flotante, colores de acento y herramientas de selección.

## Autor

Mantenido por lhwLHWjackL — [AtomGit](https://atomgit.com/lhwLHWjackL) · [GitHub](https://github.com/hackerjackL) · <1832259@aliyun.com>

## Licencia

KaTie hereda la [licencia MIT](../LICENSE) de sniplite. Los avisos de copyright upstream y los cambios están en [NOTICE.md](../NOTICE.md).

El logotipo, el icono y los gráficos de marca de KaTie son diseños originales de KaTie (véase [NOTICE.md](../NOTICE.md)).
