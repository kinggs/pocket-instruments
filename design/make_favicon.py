#!/usr/bin/env python3
# The site's favicon, from a 16 by 16 grid of whole cells (design/DESIGN.md, "Favicon").
# A stand-in until Kenny rules: three options are drawn here, A is the one wired in.
#
#   python3 design/make_favicon.py                 web/favicon.svg, favicon-32.png, favicon.ico,
#                                                  apple-touch-icon.png and the installed app's four
#                                                  icons (ICONS, below), from option A
#   python3 design/make_favicon.py --option b      the same files from option B (or c)
#   python3 design/make_favicon.py --sheet <dir>   every option's files and contact-sheet.png in <dir>
#   python3 design/make_favicon.py --check         the SVG drawn by rsvg-convert and ImageMagick, held
#                                                  to the grid at 16, 32 and 48 pixels; then every PNG
#                                                  in web/, read back by ImageMagick, held to it too
#
# Python 3 and nothing else: the PNG and the ICO are written by hand (zlib from the standard
# library), so a second run writes the same bytes. --check alone needs rsvg-convert and magick.
#
# SPDX-License-Identifier: MIT
import argparse
import os
import shutil
import struct
import subprocess
import sys
import zlib

# The tokens (design/DESIGN.md, "Tokens"). Flat colour only.
TOKENS = {
    "g": (0x14, 0x13, 0x1F),  # loom/ground, the body
    "e": (0xF2, 0xE8, 0xD0),  # loom/ecru
    "o": (0xF0, 0xB4, 0x29),  # loom/ochre
    "m": (0xF0, 0x65, 0x4A),  # loom/madder
    "t": (0x6E, 0x6A, 0x92),  # loom/thread
    "l": (0xC9, 0xC2, 0xDD),  # loom/lilac
}
NAMES = {"g": "ground", "e": "ecru", "o": "ochre", "m": "madder", "t": "thread", "l": "lilac"}

# "." is see-through. Each letter is one cell, one pixel at 16 by 16.
GRIDS = {
    # A: the weave's diamond, a beat with all four steps set (madder round ochre round ecru),
    # on the body's dark rounded square so it holds on a dark tab bar.
    "a": """
..gggggggggggg..
.ggggggmmgggggg.
ggggggmmmmgggggg
gggggmmoommggggg
ggggmmoooommgggg
gggmmooeeoommggg
ggmmooeeeeoommgg
gmmooeeeeeeoommg
gmmooeeeeeeoommg
ggmmooeeeeoommgg
gggmmooeeoommggg
ggggmmoooommgggg
gggggmmoommggggg
ggggggmmmmgggggg
.ggggggmmgggggg.
..gggggggggggg..
""",
    # B: the instrument from the front, small: the display bar above a four by four grid of
    # keys, one lit in ochre (the playhead's colour).
    "b": """
..gggggggggggg..
.glllllllllllgg.
gglllllllllllggg
gggggggggggggggg
ggttgttgttgttggg
ggttgttgttgttggg
gggggggggggggggg
ggttgoogttgttggg
ggttgoogttgttggg
gggggggggggggggg
ggttgttgttgttggg
ggttgttgttgttggg
gggggggggggggggg
ggttgttgttgttggg
.gttgttgttgttgg.
..gggggggggggg..
""",
    # C: the diamond with no ground, ecru inside madder.
    "c": """
................
.......mm.......
......mmmm......
.....mmmmmm.....
....mmmmmmmm....
...mmmmeemmmm...
..mmmmeeeemmmm..
.mmmmeeeeeemmmm.
.mmmmeeeeeemmmm.
..mmmmeeeemmmm..
...mmmmeemmmm...
....mmmmmmmm....
.....mmmmmm.....
......mmmm......
.......mm.......
................
""",
}


def grid(option):
    rows = GRIDS[option].strip().split("\n")
    assert len(rows) == 16 and all(len(r) == 16 for r in rows), option
    return rows


def raster(rows, cell, size=None, fill=None):
    """RGBA rows: each grid cell `cell` pixels square, centred in `size`; `fill` paints the
    see-through cells and the margin (the touch icon has no see-through pixels)."""
    size = size or 16 * cell
    off = (size - 16 * cell) // 2
    clear = (*TOKENS[fill], 255) if fill else (0, 0, 0, 0)
    out = []
    for y in range(size):
        line = []
        gy = (y - off) // cell
        for x in range(size):
            gx = (x - off) // cell
            ch = rows[gy][gx] if 0 <= gy < 16 and 0 <= gx < 16 and y >= off and x >= off else "."
            line.append((*TOKENS[ch], 255) if ch != "." else clear)
        out.append(line)
    return out


def png(pixels):
    h, w = len(pixels), len(pixels[0])
    raw = b"".join(b"\x00" + bytes(c for p in row for c in p) for row in pixels)

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


def ico(pngs):
    """An ICO holding PNG images (every browser since 2007 reads them)."""
    head = struct.pack("<HHH", 0, 1, len(pngs))
    offset = 6 + 16 * len(pngs)
    entries, body = b"", b""
    for size, data in pngs:
        entries += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
        body += data
    return head + entries + body


def svg(rows):
    """One path a colour, a run of cells a subpath; crisp edges, so 16 px is the grid itself."""
    paths = []
    for ch in TOKENS:
        d = []
        for y, row in enumerate(rows):
            x = 0
            while x < 16:
                if row[x] == ch:
                    n = 1
                    while x + n < 16 and row[x + n] == ch:
                        n += 1
                    d.append(f"M{x} {y}h{n}v1h-{n}z")
                    x += n
                else:
                    x += 1
        if d:
            r, g, b = TOKENS[ch]
            paths.append(f'<path fill="#{r:02X}{g:02X}{b:02X}" d="{"".join(d)}"/><!-- {NAMES[ch]} -->')
    return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" shape-rendering="crispEdges">\n'
            "<!-- Made by design/make_favicon.py from its grid. A stand-in until Kenny rules. -->\n"
            + "\n".join(paths) + "\n</svg>\n")


# The installed app's icons (issue 7, D158 item 1), named by web/rhythm.webmanifest. Each is
# (cells, size, fill): whole cells of `cells` pixels centred in `size`, so no size blurs.
#   - plain: the grid fills the square (12 and 32 px cells), the corners see-through, as the
#     favicon;
#   - maskable: opaque, the ground to every edge, the grid small enough that the diamond's
#     points (8 cells from the middle) sit inside the safe circle, 40% of the size from the
#     middle (the W3C's "maskable" rule): 9 px cells in 192 (72 of 76.8), 25 in 512 (200 of
#     204.8).
ICONS = {
    "icon-192.png": (12, 192, None),
    "icon-512.png": (32, 512, None),
    "icon-maskable-192.png": (9, 192, "g"),
    "icon-maskable-512.png": (25, 512, "g"),
    # 11 px cells (176) with 2 px of ground round them; the touch icon is opaque.
    "apple-touch-icon.png": (11, 180, "g"),
}


def files(option):
    rows = grid(option)
    p16, p32, p48 = (png(raster(rows, c)) for c in (1, 2, 3))
    return {
        "favicon.svg": svg(rows).encode(),
        "favicon-32.png": p32,
        "favicon.ico": ico([(16, p16), (32, p32), (48, p48)]),
        **{name: png(raster(rows, cell, size, fill=fill)) for name, (cell, size, fill) in ICONS.items()},
    }


def write(folder, named):
    os.makedirs(folder, exist_ok=True)
    for name, data in named.items():
        with open(os.path.join(folder, name), "wb") as f:
            f.write(data)
        print(os.path.join(folder, name))


def luminance(rgb):
    def lin(c):
        c /= 255
        return c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4
    r, g, b = (lin(c) for c in rgb)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a, b):
    la, lb = sorted((luminance(a), luminance(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


# Stand-ins for a browser's tab strip, light and dark (not any one browser's measured values).
STRIPS = {"light": (0xE3, 0xE3, 0xE3), "dark": (0x28, 0x28, 0x28)}


def sheet(folder):
    """Each option a row; in each row the light strip then the dark one, each with the icon at
    16, 32, 48 and 180 pixels, drawn as the browser gets it (the 180 is the touch icon)."""
    pad, sizes = 12, (16, 32, 48, 180)
    strip_w = pad + sum(s + pad for s in sizes)
    row_h = 180 + 2 * pad
    width, height = 2 * strip_w, len(GRIDS) * row_h
    canvas = [[(0, 0, 0)] * width for _ in range(height)]
    for r, option in enumerate(GRIDS):
        rows = grid(option)
        icons = [raster(rows, 1), raster(rows, 2), raster(rows, 3), raster(rows, 11, 180, fill="g")]
        for s, strip in enumerate(STRIPS.values()):
            x0, y0 = s * strip_w, r * row_h
            for y in range(y0, y0 + row_h):
                canvas[y][x0:x0 + strip_w] = [strip] * strip_w
            x = x0 + pad
            for img in icons:
                n = len(img)
                top = y0 + (row_h - n) // 2
                for y in range(n):
                    for i, (cr, cg, cb, ca) in enumerate(img[y]):
                        if ca:
                            canvas[top + y][x + i] = (cr, cg, cb)
                x += n + pad
        write(os.path.join(folder, option), files(option))
    write(folder, {"contact-sheet.png": png([[(*p, 255) for p in row] for row in canvas])})
    for option in GRIDS:
        used = sorted(set("".join(grid(option))) - {"."})
        print(f"option {option}: " + ", ".join(
            f"{NAMES[c]} on {k} {contrast(TOKENS[c], v):.1f}:1" for c in used for k, v in STRIPS.items()))
    print("A's rings on its ground: " + ", ".join(
        f"{NAMES[c]} {contrast(TOKENS[c], TOKENS['g']):.1f}:1" for c in "meo"))
    print("B's keys on its ground: " + ", ".join(
        f"{NAMES[c]} {contrast(TOKENS[c], TOKENS['g']):.1f}:1" for c in "tol"))


def check(path, option):
    """The SVG as a browser would rasterise it, held cell by cell to the grid."""
    for tool in ("rsvg-convert", "magick"):
        if not shutil.which(tool):
            sys.exit(f"--check needs {tool}")
    rows = grid(option)
    for cell in (1, 2, 3):
        n = 16 * cell
        drawn = subprocess.run(["rsvg-convert", "-w", str(n), "-h", str(n), path], check=True, capture_output=True).stdout
        rgba = subprocess.run(["magick", "png:-", "-depth", "8", "rgba:-"], input=drawn, check=True, capture_output=True).stdout
        want = b"".join(bytes(c for p in row for c in p) for row in raster(rows, cell))
        bad = sum(rgba[i:i + 4] != want[i:i + 4] for i in range(0, len(want), 4))
        print(f"{path} at {n} px: {bad} pixels off the grid")
        if bad:
            sys.exit(1)
    # The PNGs as a reader gets them: decoded by ImageMagick, not by this script.
    folder = os.path.dirname(path)
    for name, (cell, size, fill) in {"favicon-32.png": (2, 32, None), **ICONS}.items():
        rgba = subprocess.run(["magick", os.path.join(folder, name), "-depth", "8", "rgba:-"], check=True, capture_output=True).stdout
        want = b"".join(bytes(c for p in row for c in p) for row in raster(rows, cell, size, fill=fill))
        bad = len(want) if len(rgba) != len(want) else sum(rgba[i:i + 4] != want[i:i + 4] for i in range(0, len(want), 4))
        print(f"{os.path.join(folder, name)}, {size} by {size}: {bad} pixels off the grid")
        if bad:
            sys.exit(1)


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--option", default="a", choices=sorted(GRIDS))
    ap.add_argument("--sheet", metavar="DIR")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    web = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "web")
    if args.sheet:
        sheet(args.sheet)
    elif args.check:
        check(os.path.join(web, "favicon.svg"), args.option)
    else:
        write(os.path.relpath(web), files(args.option))
