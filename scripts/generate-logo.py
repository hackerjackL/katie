#!/usr/bin/env python3
"""Generate KaTie's original light geek logo lockup, icon SVG/PNG and Windows ICO.

The mark is original KaTie artwork: a capture frame (corner brackets), a strip of
tape with a lime stripe, a magenta pushpin and a violet tag on a light grid tile.
It is drawn entirely from the primitives in this script; no third-party logo,
icon, font outline or image asset is used or traced.
"""
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs" / "assets"
RES = ROOT / "res"
DOCS.mkdir(parents=True, exist_ok=True)
RES.mkdir(parents=True, exist_ok=True)

INK = "#0B1220"
MUTED = "#64748B"
BLUE = "#2563EB"
CYAN = "#00B8D9"
LIME = "#9BFF2F"
VIOLET = "#7C3AED"
MAGENTA = "#FF3DA6"
BG = "#F8FBFF"
GRID = "#DCE8F7"

BRACKETS = [
    [(168, 104), (104, 104), (104, 168)],
    [(344, 104), (408, 104), (408, 168)],
    [(168, 408), (104, 408), (104, 344)],
    [(344, 408), (408, 408), (408, 344)],
]


def icon_svg(scale: float = 1.0, x: float = 0.0, y: float = 0.0) -> str:
    grid = "".join(f'<path d="M{x0} 44V468" stroke="{GRID}" stroke-width="3"/>' for x0 in range(72, 500, 56))
    grid += "".join(f'<path d="M44 {y0}H468" stroke="{GRID}" stroke-width="3"/>' for y0 in range(72, 500, 56))
    brackets = "".join(
        f'<path d="M{pts[0][0]} {pts[0][1]}H{pts[1][0]}V{pts[2][1]}"/>' for pts in BRACKETS
    )
    return f'''<g transform="translate({x} {y}) scale({scale})">
  <rect x="20" y="20" width="472" height="472" rx="112" fill="{BG}" stroke="{INK}" stroke-width="24"/>
  <clipPath id="iconClip"><rect x="44" y="44" width="424" height="424" rx="88"/></clipPath>
  <g clip-path="url(#iconClip)" opacity="0.8">{grid}</g>
  <g fill="none" stroke="{CYAN}" stroke-width="16" stroke-linecap="round" stroke-linejoin="round">{brackets}</g>
  <g transform="rotate(-33 256 256)">
    <rect x="108" y="222" width="296" height="68" rx="12" fill="{BLUE}" stroke="{INK}" stroke-width="12"/>
    <rect x="126" y="252" width="260" height="14" rx="7" fill="{LIME}"/>
  </g>
  <path d="M318 236L372 250L300 336Z" fill="{INK}"/>
  <circle cx="352" cy="196" r="60" fill="{MAGENTA}" stroke="{INK}" stroke-width="14"/>
  <circle cx="352" cy="196" r="20" fill="{BG}"/>
  <rect x="120" y="330" width="52" height="52" rx="10" fill="{VIOLET}" stroke="{INK}" stroke-width="10"/>
</g>'''


def lockup_svg() -> str:
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="340" viewBox="0 0 1200 340" role="img">
<defs>
  <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0" stop-color="#FFFFFF"/><stop offset="0.55" stop-color="#F5F9FF"/><stop offset="1" stop-color="#EEF7FF"/>
  </linearGradient>
  <pattern id="grid" width="32" height="32" patternUnits="userSpaceOnUse">
    <path d="M32 0H0V32" fill="none" stroke="{GRID}" stroke-width="1"/>
  </pattern>
</defs>
<rect width="1200" height="340" rx="28" fill="url(#bg)"/>
<rect width="1200" height="340" rx="28" fill="url(#grid)" opacity="0.65"/>
{icon_svg(0.56, 38, 42)}
<text x="354" y="142" font-family="Segoe UI, Microsoft YaHei, sans-serif" font-size="78" font-weight="800" fill="{INK}">咔贴 KaTie</text>
<text x="358" y="190" font-family="Cascadia Code, Consolas, monospace" font-size="19" font-weight="700" fill="{BLUE}">NATIVE CAPTURE // PIN // ANNOTATE</text>
<rect x="358" y="214" width="430" height="8" rx="4" fill="{LIME}"/>
<text x="358" y="254" font-family="Segoe UI, Microsoft YaHei, sans-serif" font-size="18" fill="{MUTED}">浅色极客 · 高反差撞色 · 单文件免安装 · 一咔即贴</text>
<g font-family="Cascadia Code, Consolas, monospace" font-size="13" font-weight="700">
  <rect x="358" y="280" width="108" height="30" rx="15" fill="{BLUE}" opacity="0.11"/><text x="412" y="300" text-anchor="middle" fill="{BLUE}">WIN32</text>
  <rect x="478" y="280" width="92" height="30" rx="15" fill="{CYAN}" opacity="0.12"/><text x="524" y="300" text-anchor="middle" fill="{CYAN}">ZIG</text>
  <rect x="582" y="280" width="124" height="30" rx="15" fill="{MAGENTA}" opacity="0.11"/><text x="644" y="300" text-anchor="middle" fill="{MAGENTA}">LIGHT GEEK</text>
  <rect x="718" y="280" width="82" height="30" rx="15" fill="{VIOLET}" opacity="0.11"/><text x="759" y="300" text-anchor="middle" fill="{VIOLET}">MIT</text>
</g>
<circle cx="1116" cy="82" r="12" fill="{CYAN}"/><circle cx="1116" cy="258" r="8" fill="{MAGENTA}"/>
<path d="M1088 82H1030V120H982" fill="none" stroke="{CYAN}" stroke-width="3" stroke-dasharray="5 6"/>
<path d="M1088 258H1010V220H954" fill="none" stroke="{MAGENTA}" stroke-width="3" stroke-dasharray="5 6"/>
</svg>'''


def icon_svg_document() -> str:
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512" role="img">
{icon_svg()}
</svg>'''


def rounded_mask(size: int, radius: int) -> Image.Image:
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).rounded_rectangle((20, 20, size - 20, size - 20), radius=radius, fill=255)
    return mask


def line_round(draw: ImageDraw.ImageDraw, points, fill, width):
    draw.line(points, fill=fill, width=width, joint="curve")
    r = width // 2
    for x, y in points:
        draw.ellipse((x - r, y - r, x + r, y + r), fill=fill)


def draw_icon(size: int = 1024) -> Image.Image:
    s = size / 512.0
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    draw.rounded_rectangle((20 * s, 20 * s, 492 * s, 492 * s), radius=112 * s, fill=BG, outline=INK, width=int(24 * s))
    grid = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    gd = ImageDraw.Draw(grid)
    for p in range(72, 500, 56):
        gd.line((p * s, 44 * s, p * s, 468 * s), fill=GRID, width=max(1, int(3 * s)))
        gd.line((44 * s, p * s, 468 * s, p * s), fill=GRID, width=max(1, int(3 * s)))
    img.alpha_composite(Image.composite(grid, Image.new("RGBA", (size, size), (0, 0, 0, 0)), rounded_mask(size, int(88 * s))))
    draw = ImageDraw.Draw(img)
    for pts in BRACKETS:
        line_round(draw, [(x * s, y * s) for x, y in pts], CYAN, int(16 * s))

    tape = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    td = ImageDraw.Draw(tape)
    td.rounded_rectangle((108 * s, 222 * s, 404 * s, 290 * s), radius=12 * s, fill=BLUE, outline=INK, width=int(12 * s))
    td.rounded_rectangle((126 * s, 252 * s, 386 * s, 266 * s), radius=7 * s, fill=LIME)
    tape = tape.rotate(33, resample=Image.Resampling.BICUBIC, center=(256 * s, 256 * s))
    img.alpha_composite(tape)

    draw = ImageDraw.Draw(img)
    draw.polygon([(318 * s, 236 * s), (372 * s, 250 * s), (300 * s, 336 * s)], fill=INK)
    draw.ellipse((292 * s, 136 * s, 412 * s, 256 * s), fill=MAGENTA, outline=INK, width=int(14 * s))
    draw.ellipse((332 * s, 176 * s, 372 * s, 216 * s), fill=BG)
    draw.rounded_rectangle((120 * s, 330 * s, 172 * s, 382 * s), radius=10 * s, fill=VIOLET, outline=INK, width=int(10 * s))
    return img


if __name__ == "__main__":
    (DOCS / "katie-logo-light.svg").write_text(lockup_svg(), encoding="utf-8")
    (DOCS / "katie-icon-light.svg").write_text(icon_svg_document(), encoding="utf-8")
    icon = draw_icon()
    icon.save(DOCS / "katie-icon-light.png")
    icon.save(RES / "katie.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    print("Generated KaTie logo lockup, icon SVG/PNG and res/katie.ico")
