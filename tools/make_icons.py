# SPDX-License-Identifier: AGPL-3.0-or-later
"""Kitab's app icon and document icons, for every platform, from one script.

The app icon is concept F ("Ribbon"): a dark bookmark ribbon on an amber tile.
Document icons come in seven styles (tools/doc_icons.py; DESIGN.md § Document
icons): Classic is the one packages install, and Settings › File types can
switch to another where Kitab sets up its own file types (Windows outside the
Store, Linux outside Flatpak). Shapes and text are SVG drawn by MuPDF
(PyMuPDF); gradients are laid in with Pillow and numpy, since MuPDF's SVG
reader has none. Text uses MuPDF's built-in Nimbus Sans Bold (URW).

Writes (committed, so packaging needs no Python):
  assets/brand/kitab.svg                         master app icon (flat amber)
  packaging/windows/kitab.ico, doc-<ext>.ico    16-256 px; embedded in kitab.exe
  packaging/macos/Kitab.icns, doc-<ext>.icns
  packaging/linux/icons/hicolor/<n>x<n>/apps/dev.t21.kitab.png
  packaging/linux/icons/hicolor/<n>x<n>/mimetypes/dev.t21.kitab-<ext>.png
  packaging/linux/icons/hicolor/scalable/...     the SVGs
  packaging/windows/doc-<style>-<ext>.ico        the other styles, and kitab.rc listing all
  crates/kitab-os/src/doc_icon_svgs.rs           every style as SVG, for Linux to install
  assets/doc-icons/<style>/<ext>-<n>.png         Settings' previews (2x), and
  crates/kitab-ui/src/doc_icon_previews.rs       the table that embeds them

Run with the fixtures venv (it has PyMuPDF and Pillow):
  tests\\fixtures\\tools\\.venv\\Scripts\\python tools\\make_icons.py
"""
import io
import pathlib
import subprocess

import pymupdf as fitz
from PIL import Image

import doc_icons

ROOT = pathlib.Path(__file__).resolve().parent.parent
PKG = ROOT / "packaging"

AMBER_TOP = (0xF4, 0xC7, 0x66)
AMBER_BOTTOM = (0xD9, 0x92, 0x2A)
AMBER = "#E6AD48"
INK = "#17171A"

# Formats Kitab reads, with the band colour of their document icon.
DOCS = {
    "pdf": ("PDF", "#C8402A"),
    "epub": ("EPUB", "#2E8B57"),
    "md": ("MD", "#3D6FD1"),
    "adoc": ("ADOC", "#B0396E"),
    "json": ("JSON", "#B8860B"),
    "log": ("LOG", "#6B4226"),
    "ini": ("INI", "#6B7A2A"),
    "env": ("ENV", "#7A4E8C"),
    "mdx": ("MDX", "#1E5BB0"),
    "csv": ("CSV", "#217346"),
    "tsv": ("TSV", "#2E6B4F"),
    "jsonl": ("JSONL", "#9A7209"),
    "geojson": ("GEO", "#3C8D2F"),
    "toml": ("TOML", "#9C4221"),
    "properties": ("PROP", "#4E5D8C"),
    "unit": ("UNIT", "#3B4B5C"),
    "desktop": ("DESK", "#4A6FA5"),
    "inf": ("INF", "#5A5A8A"),
    "url": ("URL", "#2F6FB0"),
    "reg": ("REG", "#8A3A3A"),
    "ignore": ("IGN", "#7A5C3E"),
    "subtitles": ("SUB", "#A0428A"),
    "mobi": ("MOBI", "#8B5A2B"),
    "fb2": ("FB2", "#C2702A"),
    "cbz": ("CBZ", "#7B4FD6"),
    "cbr": ("CBR", "#7B4FD6"),
    "cb7": ("CB7", "#7B4FD6"),
    "djvu": ("DJVU", "#4F6D8F"),
    "xps": ("XPS", "#1F8A99"),
    "txt": ("TXT", "#5F6670"),
}

SIZES = [16, 24, 32, 48, 64, 128, 256, 512, 1024]


def app_svg(flat_fill: bool) -> str:
    tile = f'<rect x="64" y="64" width="896" height="896" rx="216" fill="{AMBER if flat_fill else "#fff"}"/>'
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
{tile}
<rect x="66" y="66" width="892" height="892" rx="214" fill="none" stroke="#FFFFFF" stroke-opacity="0.25" stroke-width="4"/>
<path d="M392 64 H632 V812 L512 700 L392 812 Z" fill="{INK}"/>
<path d="M392 64 H632 V96 H392 Z" fill="#000000" fill-opacity="0.25"/>
</svg>'''


def tile_mask_svg() -> str:
    return '''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
<rect x="64" y="64" width="896" height="896" rx="216" fill="#000"/></svg>'''


def render(svg: str, px: int) -> Image.Image:
    doc = fitz.open(stream=svg.encode(), filetype="svg")
    pix = doc[0].get_pixmap(matrix=fitz.Matrix(px / 1024, px / 1024), alpha=True)
    return Image.open(io.BytesIO(pix.tobytes("png"))).convert("RGBA")


def app_icon(px: int) -> Image.Image:
    # Supersample small sizes for clean edges.
    big = max(px, 256) * 2
    mask = render(tile_mask_svg(), big).split()[3]
    grad = Image.new("RGBA", (big, big))
    for y in range(big):
        t = y / (big - 1)
        c = tuple(round(a + (b - a) * t) for a, b in zip(AMBER_TOP, AMBER_BOTTOM))
        grad.paste((*c, 255), (0, y, big, y + 1))
    tile = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    tile.paste(grad, (0, 0), mask)
    fg = render(app_svg(flat_fill=False).replace('fill="#fff"', 'fill="none"'), big)
    out = Image.alpha_composite(tile, fg)
    return out.resize((px, px), Image.LANCZOS)


def doc_icon(ext: str, px: int, style: str = "classic") -> Image.Image:
    label, color = DOCS[ext]
    return doc_icons.icon(style, label, color, px)


def write_set(name: str, make, ico: pathlib.Path, icns: pathlib.Path, linux_dir: str, linux_name: str):
    images = {s: make(s) for s in SIZES}
    ico.parent.mkdir(parents=True, exist_ok=True)
    images[256].save(ico, sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)],
                     append_images=[images[s] for s in (16, 24, 32, 48, 64, 128)])
    icns.parent.mkdir(parents=True, exist_ok=True)
    images[1024].save(icns, append_images=[images[s] for s in (16, 32, 64, 128, 256, 512)])
    for s in (16, 24, 32, 48, 64, 128, 256, 512):
        d = PKG / "linux" / "icons" / "hicolor" / f"{s}x{s}" / linux_dir
        d.mkdir(parents=True, exist_ok=True)
        images[s].save(d / f"{linux_name}.png")
    print(f"{name}: {ico.relative_to(ROOT)}, {icns.relative_to(ROOT)}")


def main() -> None:
    brand = ROOT / "assets" / "brand"
    brand.mkdir(parents=True, exist_ok=True)
    (brand / "kitab.svg").write_text(app_svg(flat_fill=True), encoding="utf8")
    app_icon(1024).save(brand / "kitab-1024.png")
    scal = PKG / "linux" / "icons" / "hicolor" / "scalable"
    (scal / "apps").mkdir(parents=True, exist_ok=True)
    (scal / "mimetypes").mkdir(parents=True, exist_ok=True)
    (scal / "apps" / "dev.t21.kitab.svg").write_text(app_svg(flat_fill=True), encoding="utf8")
    write_set("app", app_icon, PKG / "windows" / "kitab.ico", PKG / "macos" / "Kitab.icns", "apps", "dev.t21.kitab")
    for ext, (label, color) in DOCS.items():
        (scal / "mimetypes" / f"dev.t21.kitab-{ext}.svg").write_text(
            doc_icons.svg("classic", label, color, 64), encoding="utf8")
        write_set(ext, lambda s, e=ext: doc_icon(e, s),
                  PKG / "windows" / f"doc-{ext}.ico", PKG / "macos" / f"doc-{ext}.icns",
                  "mimetypes", f"dev.t21.kitab-{ext}")
    other_styles()
    write_rc()
    linux_svgs()
    previews()
    # CI checks formatting: the generated tables go through rustfmt.
    subprocess.run(["rustfmt", "--edition", "2024",
                    str(ROOT / "crates" / "kitab-os" / "src" / "doc_icon_svgs.rs"),
                    str(ROOT / "crates" / "kitab-ui" / "src" / "doc_icon_previews.rs")], check=True)


ICO_SIZES = (16, 24, 32, 48, 64, 128, 256)


def other_styles() -> None:
    """Windows icons for every style but Classic (kitab.exe carries them all)."""
    for style, _ in doc_icons.STYLES[1:]:
        for ext in DOCS:
            images = {s: doc_icon(ext, s, style) for s in ICO_SIZES}
            images[256].save(PKG / "windows" / f"doc-{style}-{ext}.ico", sizes=[(s, s) for s in ICO_SIZES],
                             append_images=[images[s] for s in ICO_SIZES[:-1]])
        print(f"{style}: {len(DOCS)} icons")


def rc_ids() -> dict:
    """Format -> Classic's resource id, as kitab.rc has them (FILE_TYPES in
    kitab-os's assoc.rs points at these)."""
    import re
    rc = (PKG / "windows" / "kitab.rc").read_text(encoding="utf8")
    return {ext: int(i) for i, ext in re.findall(r'^(\d+) ICON "doc-([a-z0-9]+)\.ico"', rc, re.M)}


def write_rc() -> None:
    """kitab.rc: the app icon, then each style's document icons, style n at
    Classic's id + 100 n (kitab-os's assoc::IconStyle::offset)."""
    ids = rc_ids()
    missing = set(DOCS) - set(ids)
    assert not missing, f"no resource id for {missing}: add them to kitab.rc"
    lines = ["// SPDX-License-Identifier: AGPL-3.0-or-later",
             "// Icons in kitab.exe. GPUI loads icon 1 for the window and taskbar; file",
             "// associations point at the document icons as \"kitab.exe,-<id>\": Classic's",
             "// at 101..., each other style 100 further on (Settings › File types).",
             "// Generated by tools/make_icons.py.",
             '1 ICON "kitab.ico"']
    for n, (style, _) in enumerate(doc_icons.STYLES):
        for ext, i in sorted(ids.items(), key=lambda kv: kv[1]):
            name = f"doc-{ext}.ico" if n == 0 else f"doc-{style}-{ext}.ico"
            lines.append(f'{i + 100 * n} ICON "{name}"')
    (PKG / "windows" / "kitab.rc").write_text("\n".join(lines) + "\n", encoding="utf8")


def linux_svgs() -> None:
    """Every style as SVG (16, 24 and the rest), for Kitab to put in the user's
    icon theme on Linux."""
    out = ["// SPDX-License-Identifier: AGPL-3.0-or-later",
           "// Generated by tools/make_icons.py: don't edit.",
           "//! Document icons as SVG, by style and format: (style, format, 16 px,",
           "//! 24 px, 32 px and up). Linux puts the chosen style in the user's icon theme.",
           "",
           "pub const DOC_ICON_SVGS: &[(&str, &str, &str, &str, &str)] = &["]
    for style, _ in doc_icons.STYLES:
        for ext, (label, color) in DOCS.items():
            svgs = [doc_icons.svg(style, label, color, p) for p in (16, 24, 64)]
            out.append(f'    ("{style}", "{ext}", r##"{svgs[0]}"##, r##"{svgs[1]}"##, r##"{svgs[2]}"##),')
    out.append("];")
    (ROOT / "crates" / "kitab-os" / "src" / "doc_icon_svgs.rs").write_text("\n".join(out) + "\n", encoding="utf8")


PREVIEW_TYPES = {16: ("pdf", "epub", "json", "md"), 24: ("pdf", "epub", "json", "md"),
                 48: ("pdf", "epub", "md", "json", "csv", "txt", "cbz")}


def previews() -> None:
    """Settings › File types shows each style: the icons at 16, 24 and 48 px,
    drawn at twice the size for sharp screens."""
    base = ROOT / "assets" / "doc-icons"
    rows = []
    for style, _ in doc_icons.STYLES:
        (base / style).mkdir(parents=True, exist_ok=True)
        for n, exts in PREVIEW_TYPES.items():
            for ext in exts:
                label, color = DOCS[ext]
                ls, units = doc_icons.layers(style, label, color, n)
                path = base / style / f"{ext}-{n}.png"
                doc_icons.render(ls, units, n * 2).save(path, optimize=True)
                rel = f"doc-icons/{style}/{ext}-{n}.png"
                rows.append(f'    ("{rel}", include_bytes!("../../../assets/{rel}")),')
    out = ["// SPDX-License-Identifier: AGPL-3.0-or-later",
           "// Generated by tools/make_icons.py: don't edit.",
           "//! Settings › File types' previews of each document icon style.",
           "",
           "pub const DOC_ICON_PREVIEWS: &[(&str, &[u8])] = &["] + rows + ["];"]
    (ROOT / "crates" / "kitab-ui" / "src" / "doc_icon_previews.rs").write_text("\n".join(out) + "\n", encoding="utf8")


if __name__ == "__main__":
    main()
