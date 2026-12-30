#!/usr/bin/env python3
"""Generate KaTie's light geek-style README artwork as deterministic SVG."""
import json
import math
from pathlib import Path
from xml.sax.saxutils import escape

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "assets"
OUT.mkdir(parents=True, exist_ok=True)
BENCH = json.loads((ROOT / "docs" / "benchmark-results.json").read_text(encoding="utf-8"))

INK = "#0F172A"
MUTED = "#64748B"
BLUE = "#2563EB"
CYAN = "#0891B2"
VIOLET = "#7C3AED"
GREEN = "#059669"
AMBER = "#D97706"
GRID = "#DDE7F3"
CARD = "#FFFFFF"
BG = "#F7FAFF"


def svg(width: int, height: int, body: str) -> str:
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" role="img">
<defs>
  <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0" stop-color="#FFFFFF"/>
    <stop offset="0.55" stop-color="#F4F8FF"/>
    <stop offset="1" stop-color="#EEF6FF"/>
  </linearGradient>
  <pattern id="grid" width="32" height="32" patternUnits="userSpaceOnUse">
    <path d="M32 0H0V32" fill="none" stroke="{GRID}" stroke-width="1"/>
  </pattern>
  <filter id="shadow" x="-20%" y="-20%" width="140%" height="140%">
    <feDropShadow dx="0" dy="10" stdDeviation="14" flood-color="#1E3A8A" flood-opacity="0.10"/>
  </filter>
  <linearGradient id="accent" x1="0" y1="0" x2="1" y2="0">
    <stop offset="0" stop-color="{BLUE}"/>
    <stop offset="0.55" stop-color="{CYAN}"/>
    <stop offset="1" stop-color="{VIOLET}"/>
  </linearGradient>
</defs>
<rect width="{width}" height="{height}" rx="28" fill="url(#bg)"/>
<rect width="{width}" height="{height}" rx="28" fill="url(#grid)" opacity="0.65"/>
{body}
</svg>'''


COPY = {
    "zh": {
        "title": "咔贴 KaTie",
        "subtitle": "一咔即贴。原生、轻量、免安装的 Windows 截图 / 贴图 / 标注工具。",
        "keys": "F1 截图  ·  F3 贴图  ·  Enter 复制  ·  Esc 取消",
        "perf_title": "KaTie 截图性能对比",
        "perf_sub": "端到端 CLI 全屏截图（{display}）+ PNG 输出，越低越好 · 本机 {runs} 次采样",
        "perf_legend": "平均值 · 半透明为 min/max 范围",
    },
    "en": {
        "title": "KaTie",
        "subtitle": "Snap, pin and annotate — native, lightweight and portable for Windows.",
        "keys": "F1 Capture  ·  F3 Pin  ·  Enter Copy  ·  Esc Cancel",
        "perf_title": "KaTie capture performance",
        "perf_sub": "End-to-end CLI full-screen capture ({display}) with PNG output, lower is better · {runs} local samples",
        "perf_legend": "Average · translucent band is the min/max range",
    },
}


def banner(lang: str = "zh") -> str:
    copy = COPY[lang]
    pills = [
        ("ZIG CORE", BLUE),
        ("WIN32 NATIVE", CYAN),
        ("DXGI / GDI", VIOLET),
        ("800 KiB", GREEN),
        ("MIT", AMBER),
    ]
    pill_svg = []
    x = 64
    for text, color in pills:
        w = 38 + len(text) * 10
        pill_svg.append(
            f'<rect x="{x}" y="292" width="{w}" height="34" rx="17" fill="{color}" opacity="0.10"/>'
            f'<text x="{x + w / 2}" y="314" text-anchor="middle" font-family="Cascadia Code, Consolas, monospace" font-size="13" font-weight="700" fill="{color}">{escape(text)}</text>'
        )
        x += w + 12

    steps = [("F1", "CAPTURE", BLUE), ("SELECT", "SMART SNAP", CYAN), ("ANNOTATE", "12 TOOLS", VIOLET), ("F3 / ENTER", "PIN / COPY", GREEN)]
    step_svg = []
    sx = 64
    for i, (title, sub, color) in enumerate(steps):
        step_svg.append(
            f'<rect x="{sx}" y="350" width="230" height="66" rx="16" fill="{CARD}" stroke="{GRID}" filter="url(#shadow)"/>'
            f'<circle cx="{sx + 28}" cy="383" r="8" fill="{color}"/>'
            f'<text x="{sx + 46}" y="379" font-family="Cascadia Code, Consolas, monospace" font-size="14" font-weight="700" fill="{INK}">{title}</text>'
            f'<text x="{sx + 46}" y="399" font-family="Cascadia Code, Consolas, monospace" font-size="11" fill="{MUTED}">{sub}</text>'
        )
        if i < len(steps) - 1:
            step_svg.append(f'<path d="M{sx + 238} 383H{sx + 264}" stroke="{color}" stroke-width="2" stroke-dasharray="4 5"/><path d="M{sx + 260} 378l6 5-6 5" fill="none" stroke="{color}" stroke-width="2"/>')
        sx += 276

    return svg(1200, 460, f'''
<g opacity="0.55">
  <path d="M40 112H150V156H220" fill="none" stroke="{CYAN}" stroke-width="2"/>
  <path d="M1160 76H1080V120H1018" fill="none" stroke="{VIOLET}" stroke-width="2"/>
  <circle cx="40" cy="112" r="4" fill="{CYAN}"/><circle cx="1160" cy="76" r="4" fill="{VIOLET}"/>
  <path d="M1140 228H1040V262H980" fill="none" stroke="{BLUE}" stroke-width="2"/>
  <circle cx="1140" cy="228" r="4" fill="{BLUE}"/>
</g>
<rect x="64" y="44" width="252" height="30" rx="15" fill="{BLUE}" opacity="0.10"/>
<text x="190" y="64" text-anchor="middle" font-family="Cascadia Code, Consolas, monospace" font-size="12" font-weight="700" fill="{BLUE}">KATIE // NATIVE WINDOWS TOOLKIT</text>
<text x="64" y="142" font-family="Segoe UI, Microsoft YaHei, sans-serif" font-size="64" font-weight="800" fill="{INK}">{escape(copy["title"])}</text>
<text x="66" y="184" font-family="Segoe UI, Microsoft YaHei, sans-serif" font-size="21" fill="{MUTED}">{escape(copy["subtitle"])}</text>
<rect x="64" y="208" width="436" height="8" rx="4" fill="url(#accent)"/>
<text x="66" y="250" font-family="Cascadia Code, Consolas, monospace" font-size="14" fill="{INK}">{escape(copy["keys"])}</text>
<g>{"".join(pill_svg)}</g>
<g>{"".join(step_svg)}</g>
<g transform="translate(760 48)" filter="url(#shadow)">
  <rect width="376" height="222" rx="20" fill="{CARD}" stroke="{GRID}"/>
  <rect width="376" height="38" rx="20" fill="#EFF6FF"/>
  <circle cx="24" cy="19" r="5" fill="#F87171"/><circle cx="42" cy="19" r="5" fill="#FBBF24"/><circle cx="60" cy="19" r="5" fill="#34D399"/>
  <text x="188" y="24" text-anchor="middle" font-family="Cascadia Code, Consolas, monospace" font-size="12" fill="{MUTED}">katie --status</text>
  <text x="28" y="78" font-family="Cascadia Code, Consolas, monospace" font-size="14" fill="{GREEN}">$ katie capture</text>
  <text x="28" y="108" font-family="Cascadia Code, Consolas, monospace" font-size="13" fill="{INK}">[ok] 2560 × 1600  ·  DXGI  ·  0.8 MiB</text>
  <text x="28" y="138" font-family="Cascadia Code, Consolas, monospace" font-size="13" fill="{INK}">[ok] auto-copy original  ·  snap pins</text>
  <text x="28" y="168" font-family="Cascadia Code, Consolas, monospace" font-size="13" fill="{INK}">[ok] F1 / F3 / Enter / Esc hotkeys</text>
  <rect x="28" y="188" width="150" height="6" rx="3" fill="{GRID}"/>
  <rect x="28" y="188" width="118" height="6" rx="3" fill="url(#accent)"/>
</g>
''')


def performance_chart(lang: str = "zh") -> str:
    copy = COPY[lang]
    display = BENCH["display"].replace("x", " × ")
    runs = BENCH["runs"]
    dxgi, gdi = BENCH["dxgi"], BENCH["gdi"]
    rows = [
        ("DXGI", "Fast path", dxgi["avg_ms"], dxgi["min_ms"], dxgi["max_ms"], BLUE),
        ("GDI", "Compatibility", gdi["avg_ms"], gdi["min_ms"], gdi["max_ms"], VIOLET),
    ]
    max_value = float(max(100, math.ceil(max(row[4] for row in rows) / 100) * 100))
    chart_x, chart_w = 240, 620
    row_svg = []
    for i, (name, sub, avg, lo, hi, color) in enumerate(rows):
        y = 150 + i * 112
        bar_w = chart_w * avg / max_value
        lo_w = chart_w * lo / max_value
        hi_w = chart_w * hi / max_value
        row_svg.append(
            f'<text x="64" y="{y + 8}" font-family="Cascadia Code, Consolas, monospace" font-size="18" font-weight="700" fill="{INK}">{name}</text>'
            f'<text x="64" y="{y + 30}" font-family="Segoe UI, Microsoft YaHei, sans-serif" font-size="12" fill="{MUTED}">{sub}</text>'
            f'<rect x="{chart_x}" y="{y - 22}" width="{chart_w}" height="34" rx="10" fill="#EAF2FF"/>'
            f'<rect x="{chart_x}" y="{y - 22}" width="{hi_w:.1f}" height="34" rx="10" fill="{color}" opacity="0.16"/>'
            f'<rect x="{chart_x}" y="{y - 22}" width="{bar_w:.1f}" height="34" rx="10" fill="{color}" opacity="0.88"/>'
            f'<circle cx="{chart_x + lo_w:.1f}" cy="{y - 5}" r="4" fill="{CARD}" stroke="{color}" stroke-width="2"/>'
            f'<text x="{chart_x + chart_w + 18}" y="{y + 2}" font-family="Cascadia Code, Consolas, monospace" font-size="18" font-weight="700" fill="{color}">{avg:.1f} ms</text>'
        )
    ticks = []
    for t in range(0, int(max_value) + 1, 100):
        x = chart_x + chart_w * t / max_value
        ticks.append(
            f'<path d="M{x:.1f} 104V338" stroke="{GRID}" stroke-dasharray="3 6"/>'
            f'<text x="{x:.1f}" y="364" text-anchor="middle" font-family="Cascadia Code, Consolas, monospace" font-size="11" fill="{MUTED}">{t} ms</text>'
        )
    return svg(1000, 430, f'''
<rect x="40" y="34" width="430" height="30" rx="15" fill="{CYAN}" opacity="0.10"/>
<text x="255" y="54" text-anchor="middle" font-family="Cascadia Code, Consolas, monospace" font-size="12" font-weight="700" fill="{CYAN}">CAPTURE BENCHMARK // {display}</text>
<text x="44" y="96" font-family="Segoe UI, Microsoft YaHei, sans-serif" font-size="25" font-weight="800" fill="{INK}">{escape(copy["perf_title"])}</text>
<text x="44" y="120" font-family="Segoe UI, Microsoft YaHei, sans-serif" font-size="13" fill="{MUTED}">{escape(copy["perf_sub"].format(display=display, runs=runs))}</text>
<g>{"".join(ticks)}</g>
<g>{"".join(row_svg)}</g>
<rect x="64" y="392" width="12" height="12" rx="3" fill="{BLUE}" opacity="0.88"/>
<text x="84" y="403" font-family="Cascadia Code, Consolas, monospace" font-size="11" fill="{MUTED}">{escape(copy["perf_legend"])}</text>
''')


if __name__ == "__main__":
    for lang, suffix in (("zh", ""), ("en", "-en")):
        banner_path = OUT / f"katie-banner-light{suffix}.svg"
        perf_path = OUT / f"katie-performance-light{suffix}.svg"
        banner_path.write_text(banner(lang), encoding="utf-8")
        perf_path.write_text(performance_chart(lang), encoding="utf-8")
        print(f"Generated: {banner_path}")
        print(f"Generated: {perf_path}")
