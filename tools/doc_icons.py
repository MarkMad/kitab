# SPDX-License-Identifier: AGPL-3.0-or-later
"""Document icon styles (DESIGN.md § Document icons), used by make_icons.py.

Seven styles, each for every format Kitab opens. Five are a page: Classic
(paper page, coloured band, ribbon in the format's colour), Modern (the page in
the format's colour, a soft gradient), Dark (a charcoal page, the label in the
format's colour), Dark modern (Modern in a deep shade of the colour) and
Outline (a white page drawn in the colour, the label on a chip). Two are not:
Tile (a rounded square in the colour, the label on it, like an app icon) and
Glyph (the same square with a symbol for the kind of file: a book for ebooks,
braces for JSON, a table for CSV; the label under it at 64 px and up).

An icon is a list of layers, each an SVG element with PAINT where its fill or
stroke goes, and a paint: a colour, or a linear gradient. The same layers give
the SVG (Linux icon themes, gradients and all) and the pixels: MuPDF draws each
layer's shape (its SVG reader has no gradients) and numpy lays in the paint.

Below 32 px a style has its own drawing on the pixel grid (16 and 24), with
the label as large as the page allows and shortened to fit (EPUB is EPB at
16 px), so the smallest list view still says what the file is.
"""
import io
from dataclasses import dataclass

import numpy as np
import pymupdf as fitz
from PIL import Image

# id, name. The first is the default, and the only style the Microsoft Store,
# macOS and Flatpak builds have (their icons are fixed in the package).
STYLES = [
    ("classic", "Classic"),
    ("modern", "Modern"),
    ("dark", "Dark"),
    ("dark-modern", "Dark modern"),
    ("outline", "Outline"),
    ("tile", "Tile"),
    ("glyph", "Glyph"),
]

SHORT3 = {"EPUB": "EPB", "ADOC": "ADC", "JSON": "JSN", "JSONL": "JSL", "TOML": "TML", "PROP": "PRP",
          "UNIT": "UNT", "DESK": "DSK", "MOBI": "MBI", "DJVU": "DJV"}
SHORT4 = {"JSONL": "JSNL"}

# Nimbus Sans Bold in MuPDF; a Linux desktop finds its own sans.
RASTER_FONT = "Helvetica"
SVG_FONT = "'Nimbus Sans',Helvetica,Arial,'Liberation Sans',sans-serif"


@dataclass
class Lin:
    """A linear gradient from (x1, y1) to (x2, y2) in the icon's own units;
    stops are (offset, colour, opacity)."""
    x1: float
    y1: float
    x2: float
    y2: float
    stops: list


def rgb(hex_: str) -> tuple:
    n = int(hex_.lstrip("#"), 16)
    return (n >> 16, (n >> 8) & 255, n & 255)


def mix(hex_: str, t: float, to: str) -> str:
    """`hex_` moved `t` of the way to white ("w") or black ("k")."""
    k = 255 if to == "w" else 0
    return "#%02X%02X%02X" % tuple(round(c + (k - c) * t) for c in rgb(hex_))


# ── designs ──────────────────────────────────────────────────────────────

PAGE = "M14 4H40L54 18V56Q54 60 50 60H14Q10 60 10 56V8Q10 4 14 4Z"
FOLD = "M40 4V14Q40 18 44 18H54Z"


# Glyph style: the symbol for each label, drawn as strokes on a 24-unit grid.
GLYPH_OF = {"PDF": "page", "XPS": "page", "DJVU": "page", "EPUB": "book", "MOBI": "book", "FB2": "book",
            "MD": "hash", "MDX": "hash", "ADOC": "hash", "JSON": "braces", "JSONL": "braces", "GEO": "pin",
            "CSV": "table", "TSV": "table", "TXT": "lines", "LOG": "lines", "URL": "link", "IGN": "slash",
            "SUB": "cc", "CBZ": "bubble", "CBR": "bubble", "CB7": "bubble"}  # the rest: settings sliders
GLYPHS = {
    "page": "M6.5 3H14L18.5 7.5V21H6.5Z M14 3V7.5H18.5 M9 12H15 M9 15.5H15",
    "book": "M4 5.5C4 4.7 4.7 4 5.5 4H11V20H5.5C4.7 20 4 19.3 4 18.5Z "
            "M20 5.5C20 4.7 19.3 4 18.5 4H13V20H18.5C19.3 20 20 19.3 20 18.5Z",
    "hash": "M9.5 4L7.5 20 M16.5 4L14.5 20 M5 9H20 M4 15H19",
    "braces": "M9 4C7 4 6.5 5 6.5 7V9C6.5 10.5 5.5 11.5 4 12C5.5 12.5 6.5 13.5 6.5 15V17C6.5 19 7 20 9 20 "
              "M15 4C17 4 17.5 5 17.5 7V9C17.5 10.5 18.5 11.5 20 12C18.5 12.5 17.5 13.5 17.5 15V17C17.5 19 17 20 15 20",
    "pin": "M12 21C12 21 6 15.5 6 10A6 6 0 0 1 18 10C18 15.5 12 21 12 21Z M12 8A2 2 0 1 0 12 12A2 2 0 1 0 12 8Z",
    "table": "M4 5H20V19H4Z M4 10H20 M4 14.5H20 M10 5V19",
    "lines": "M5 6H19 M5 10H19 M5 14H15 M5 18H17",
    "sliders": "M4 7H13 M17 7H20 M4 17H7 M11 17H20 M15 5V9 M9 15V19",
    "link": "M10 14A4 4 0 0 0 15.7 14L18.7 11A4 4 0 0 0 13 5.3L12 6.3 "
            "M14 10A4 4 0 0 0 8.3 10L5.3 13A4 4 0 0 0 11 18.7L12 17.7",
    "slash": "M12 3.5A8.5 8.5 0 1 0 12 20.5A8.5 8.5 0 1 0 12 3.5Z M6 6L18 18",
    "cc": "M3 6H21V18H3Z M10.5 10.5A2 2 0 1 0 10.5 13.5 M16.5 10.5A2 2 0 1 0 16.5 13.5",
    "bubble": "M4 6.5C4 5.1 5.1 4 6.5 4H17.5C18.9 4 20 5.1 20 6.5V13.5C20 14.9 18.9 16 17.5 16H10L6 20V16"
              "C4.9 16 4 15 4 13.5Z",
}


def glyph(label: str, x: float, y: float, size: float, width: float) -> str:
    sc = size / 24
    return (f'<path transform="translate({x} {y}) scale({sc:.4f})" d="{GLYPHS[GLYPH_OF.get(label, "sliders")]}" '
            f'fill="none" stroke="PAINT" stroke-width="{width / sc:.3f}" stroke-linecap="round" '
            f'stroke-linejoin="round"/>')


def tile_paint(c: str, x: float, y: float, w: float, h: float) -> Lin:
    return Lin(x, y, x + 0.7 * w, y + h, [(0, mix(c, 0.25, "w"), 1), (1, mix(c, 0.2, "k"), 1)])


def text(label: str, x: float, y: float, size: float, squeeze: float = 1.0) -> str:
    # FONT is filled in per output; squeeze narrows it (small sizes).
    if squeeze != 1.0:
        return (f'<text transform="scale({squeeze} 1)" x="{x / squeeze:.2f}" y="{y:.2f}" font-family="FONT" '
                f'font-weight="bold" font-size="{size:.2f}" text-anchor="middle" fill="PAINT">{label}</text>')
    return (f'<text x="{x:.2f}" y="{y:.2f}" font-family="FONT" font-weight="bold" '
            f'font-size="{size:.2f}" text-anchor="middle" fill="PAINT">{label}</text>')


def large(style: str, label: str, c: str, mid: bool) -> list:
    """64-unit drawing for 32 px and up; `mid` (under 64 px) sets the label larger."""
    k = 1.32 if mid else 1.0
    fs = (13 if len(label) <= 3 else 10.4 if len(label) == 4 else 8.4) * k
    fill = lambda d: f'<path d="{d}" fill="PAINT"/>'
    line = lambda d, w: f'<path d="{d}" fill="none" stroke="PAINT" stroke-width="{w}" stroke-linejoin="round"/>'
    rect = lambda x, y, w, h, r=0: f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="PAINT"/>'
    page_lin = lambda a, b: Lin(10, 4, 10 + 0.7 * 44, 60, [(0, a, 1), (1, b, 1)])
    sheen = lambda o: Lin(0, 4, 0, 60, [(0, "#FFFFFF", o), (0.45, "#FFFFFF", 0)])
    if style == "classic":
        return [
            (fill(PAGE), "#FBFAF7"), (line(PAGE, 0.8), "#C9C4B8"),
            (rect(10, 35, 44, 18), c),
            (fill(FOLD), "#E4DED2"), (line(FOLD, 0.8), "#C9C4B8"),
            (fill("M16 4H22V18L19 15.6L16 18Z"), c),
            (rect(25.5, 23, 21, 1.7, 0.85), "#D8D3C8"), (rect(25.5, 27.5, 21, 1.7, 0.85), "#D8D3C8"),
            (text(label, 32, 44 + fs * 0.36, fs), "#FFFFFF"),
        ]
    if style in ("modern", "dark-modern"):
        modern = style == "modern"
        a, b = (mix(c, 0.28, "w"), mix(c, 0.18, "k")) if modern else (mix(c, 0.45, "k"), mix(c, 0.78, "k"))
        ls = fs * 1.1
        layers = [(fill(PAGE), page_lin(a, b)), (fill(PAGE), sheen(0.22 if modern else 0.14))]
        if not modern:
            layers.append((line(PAGE, 0.9), ("#FFFFFF", 0.1)))
        return layers + [
            (fill(FOLD), ("#FFFFFF", 0.38 if modern else 0.2)),
            (text(label, 32, 41 + ls * 0.36, ls), "#FFFFFF" if modern else mix(c, 0.6, "w")),
            (rect(22, 50, 20, 2, 1), ("#FFFFFF", 0.45) if modern else (mix(c, 0.35, "w"), 0.7)),
        ]
    if style == "dark":
        return [
            (fill(PAGE), "#232326"), (line(PAGE, 0.9), "#45454B"),
            (fill(FOLD), "#34343A"), (line(FOLD, 0.9), "#45454B"),
            (rect(16, 23, 18, 1.7, 0.85), "#3E3E44"), (rect(16, 27.5, 26, 1.7, 0.85), "#3E3E44"),
            (text(label, 32, 44 + fs * 0.36, fs), mix(c, 0.35, "w")),
            (rect(16, 52, 32, 2.4, 1.2), mix(c, 0.2, "w")),
        ]
    if style == "outline":
        ls = fs * 0.86
        return [
            (fill(PAGE), "#FFFFFF"), (line(PAGE, 2.2), c),
            (fill(FOLD), mix(c, 0.82, "w")), (line(FOLD, 2.2), c),
            (rect(13, 35, 38, 19, 3.5), c),
            (text(label, 32, 44.5 + ls * 0.36, ls), "#FFFFFF"),
        ]
    if style in ("tile", "glyph"):
        sq = rect(6, 6, 52, 52, 14)
        base = [(sq, tile_paint(c, 6, 6, 52, 52)), (sq, Lin(0, 6, 0, 58, [(0, "#FFFFFF", 0.18), (0.5, "#FFFFFF", 0)]))]
        if style == "tile":
            ts = (17 if len(label) <= 3 else 13.5 if len(label) == 4 else 11) * (1.15 if mid else 1)
            return base + [(text(label, 32, 32 + ts * 0.36, ts), "#FFFFFF")]
        if mid:
            return base + [(glyph(label, 14, 14, 36, 2.6), "#FFFFFF")]
        return base + [(glyph(label, 18, 11, 28, 2.6), "#FFFFFF"),
                       (text(label, 32, 51.5, 8.5), ("#FFFFFF", 0.9))]
    raise ValueError(style)


def small(style: str, label: str, c: str, px: int) -> list:
    """The 16 or 24 px drawing, on whole pixels of a `px`-unit grid."""
    s16 = px == 16
    lab = (SHORT3.get(label, label)[:3]) if s16 else (SHORT4.get(label, label)[:4])
    x0, y0, x1, y1, f = (1, 0, 15, 16, 4) if s16 else (2, 1, 22, 23, 6)
    page = f"M{x0} {y0}H{x1 - f}L{x1} {y0 + f}V{y1}H{x0}Z"
    fold = f"M{x1 - f} {y0}V{y0 + f}H{x1}Z"
    inner = f"M{x0 + 1} {y0 + 1}H{x1 - f}V{y0 + f + 1}H{x1 - 1}V{y1 - 1}H{x0 + 1}Z"
    fsz = (7 if len(lab) <= 2 else 6.2) if s16 else (8.6 if len(lab) <= 3 else 7.2)
    cx = (x0 + x1) / 2
    band_y, band_h = (8, 8) if s16 else (12, 10)
    ty = band_y + band_h / 2 + fsz * 0.36
    sq = 0.9
    fill = lambda d: f'<path d="{d}" fill="PAINT"/>'
    rect = lambda x, y, w, h: f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="PAINT"/>'
    band = rect(x0 + 1, band_y, x1 - x0 - 2, band_h)
    if style == "classic":
        layers = [(fill(page), "#C9C4B8"), (fill(inner), "#FBFAF7"), (fill(fold), "#E4DED2"), (band, c)]
        if not s16:
            layers.append((rect(x0 + 3, y0, 2, 5), c))
        return layers + [(text(lab, cx, ty, fsz, sq), "#FFFFFF")]
    if style in ("modern", "dark-modern"):
        modern = style == "modern"
        a, b = (mix(c, 0.28, "w"), mix(c, 0.18, "k")) if modern else (mix(c, 0.45, "k"), mix(c, 0.78, "k"))
        size = fsz + (0.4 if s16 else 0.8)
        return [
            (fill(page), Lin(x0, y0, x0 + 0.7 * (x1 - x0), y1, [(0, a, 1), (1, b, 1)])),
            (fill(fold), ("#FFFFFF", 0.4 if modern else 0.22)),
            (text(lab, cx, (y0 + y1) / 2 + size * 0.36 + 0.5, size, sq), "#FFFFFF" if modern else mix(c, 0.6, "w")),
        ]
    if style == "dark":
        size = fsz + 0.4
        return [
            (fill(page), "#4A4A50"), (fill(inner), "#232326"), (fill(fold), "#3A3A40"),
            (rect(x0 + 2, y1 - (2 if s16 else 3), x1 - x0 - 4, 1), mix(c, 0.2, "w")),
            (text(lab, cx, (y0 + y1) / 2 + size * 0.36 + 0.5, size, sq), mix(c, 0.45, "w")),
        ]
    if style == "outline":
        return [(fill(page), c), (fill(inner), "#FFFFFF"), (fill(fold), mix(c, 0.8, "w")), (band, c),
                (text(lab, cx, ty, fsz, sq), "#FFFFFF")]
    rrect = lambda x, y, w, h, r: f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="PAINT"/>'
    if style == "tile":
        y, h, r = (1, 14, 3) if s16 else (2, 20, 4.5)
        size = (7.4 if len(lab) <= 2 else 6.4) if s16 else (9 if len(lab) <= 3 else 7.6)
        return [(rrect(0, y, px, h, r), tile_paint(c, 0, y, px, h)),
                (text(lab, px / 2, px / 2 + size * 0.36, size, sq), "#FFFFFF")]
    if style == "glyph":
        g = 12 if s16 else 17
        return [(rrect(0, 0, px, px, 3.5 if s16 else 5), tile_paint(c, 0, 0, px, px)),
                (glyph(label, (px - g) / 2, (px - g) / 2, g, 1.5 if s16 else 1.8), "#FFFFFF")]
    raise ValueError(style)


def layers(style: str, label: str, c: str, px: int) -> tuple:
    """(layers, grid units) for an icon drawn `px` pixels square."""
    if px < 32:
        n = 16 if px < 20 else 24
        return small(style, label, c, n), n
    return large(style, label, c, mid=px < 64), 64


# ── output ───────────────────────────────────────────────────────────────

def _paint(p) -> tuple:
    """(colour or Lin, opacity)."""
    if isinstance(p, tuple):
        return p
    return p, 1.0


def to_svg(ls: list, units: int) -> str:
    defs, body = [], []
    for i, (el, p) in enumerate(ls):
        paint, op = _paint(p)
        if isinstance(paint, Lin):
            stops = "".join(f'<stop offset="{o}" stop-color="{col}" stop-opacity="{a}"/>' for o, col, a in paint.stops)
            defs.append(f'<linearGradient id="g{i}" gradientUnits="userSpaceOnUse" x1="{paint.x1}" y1="{paint.y1}" '
                        f'x2="{paint.x2:.2f}" y2="{paint.y2}">{stops}</linearGradient>')
            value = f"url(#g{i})"
        else:
            value = paint
        el = el.replace("PAINT", value).replace("FONT", SVG_FONT)
        if op != 1.0:
            el = el.replace("/>", f' opacity="{op}"/>', 1) if not el.startswith("<text") else \
                el.replace("<text ", f'<text opacity="{op}" ', 1)
        body.append(el)
    d = f"<defs>{''.join(defs)}</defs>" if defs else ""
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {units} {units}" width="{units}" '
            f'height="{units}">{d}{"".join(body)}</svg>')


def _mask(el: str, units: int, side: int) -> np.ndarray:
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {units} {units}" width="{units}" height="{units}">'
           f'{el.replace("PAINT", "#000000").replace("FONT", RASTER_FONT)}</svg>')
    doc = fitz.open(stream=svg.encode(), filetype="svg")
    pix = doc[0].get_pixmap(matrix=fitz.Matrix(side / units, side / units), alpha=True)
    img = Image.open(io.BytesIO(pix.tobytes("png"))).convert("RGBA")
    if img.size != (side, side):
        img = img.resize((side, side), Image.LANCZOS)
    return np.asarray(img, dtype=np.float32)[:, :, 3] / 255.0


def _fill(paint, units: int, side: int) -> np.ndarray:
    """RGBA (0-1 floats) of a paint over the whole square."""
    out = np.zeros((side, side, 4), dtype=np.float32)
    if not isinstance(paint, Lin):
        out[:, :, :3] = np.array(rgb(paint), dtype=np.float32) / 255.0
        out[:, :, 3] = 1.0
        return out
    g = paint
    scale = units / side
    ys, xs = np.mgrid[0:side, 0:side].astype(np.float32)
    x, y = (xs + 0.5) * scale, (ys + 0.5) * scale
    dx, dy = g.x2 - g.x1, g.y2 - g.y1
    t = np.clip(((x - g.x1) * dx + (y - g.y1) * dy) / (dx * dx + dy * dy), 0, 1)
    offs = np.array([s[0] for s in g.stops], dtype=np.float32)
    cols = np.array([[*rgb(s[1]), s[2] * 255] for s in g.stops], dtype=np.float32) / 255.0
    for ch in range(4):
        out[:, :, ch] = np.interp(t, offs, cols[:, ch])
    return out


def render(ls: list, units: int, px: int) -> Image.Image:
    """The icon `px` pixels square. Small drawings are drawn 8 times over and
    boxed down, so whole-pixel edges stay sharp; large ones are supersampled."""
    side = px * 8 if units < 64 else max(px, 256) * 2
    acc = np.zeros((side, side, 4), dtype=np.float32)
    for el, p in ls:
        paint, op = _paint(p)
        col = _fill(paint, units, side)
        a = _mask(el, units, side) * col[:, :, 3] * op
        # Source over, straight alpha.
        out_a = a + acc[:, :, 3] * (1 - a)
        safe = np.where(out_a > 0, out_a, 1)
        for ch in range(3):
            acc[:, :, ch] = (col[:, :, ch] * a + acc[:, :, ch] * acc[:, :, 3] * (1 - a)) / safe
        acc[:, :, 3] = out_a
    img = Image.fromarray(np.clip(acc * 255 + 0.5, 0, 255).astype(np.uint8), "RGBA")
    return img.resize((px, px), Image.BOX if units < 64 else Image.LANCZOS)


def icon(style: str, label: str, c: str, px: int) -> Image.Image:
    ls, units = layers(style, label, c, px)
    return render(ls, units, px)


def svg(style: str, label: str, c: str, px: int) -> str:
    ls, units = layers(style, label, c, px)
    return to_svg(ls, units)
