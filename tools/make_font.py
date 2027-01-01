#!/usr/bin/env python3
"""Builds web/pup.woff, the game's pixel font, from the drawings below.

One font pixel is an eighth of the font size, so text is sharp at 16, 24, 32
and 48 px. Needs fontTools. Run it again after changing a letter:

    python3 tools/make_font.py
"""
import sys
from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

PX = 100

# Rows from the top. Letters stand on the baseline; the ones listed in LOW
# reach that many pixels below it.
GLYPHS = {
    "A": ".###. #...# #...# ##### #...# #...# #...#",
    "B": "####. #...# #...# ####. #...# #...# ####.",
    "C": ".###. #...# #.... #.... #.... #...# .###.",
    "D": "####. #...# #...# #...# #...# #...# ####.",
    "E": "#### #... #... ###. #... #... ####",
    "F": "#### #... #... ###. #... #... #...",
    "G": ".###. #...# #.... #.### #...# #...# .###.",
    "H": "#...# #...# #...# ##### #...# #...# #...#",
    "I": "### .#. .#. .#. .#. .#. ###",
    "J": "..### ...#. ...#. ...#. ...#. #..#. .##..",
    "K": "#...# #..#. #.#.. ##... #.#.. #..#. #...#",
    "L": "#... #... #... #... #... #... ####",
    "M": "#...# ##.## #.#.# #.#.# #...# #...# #...#",
    "N": "#...# ##..# ##..# #.#.# #..## #..## #...#",
    "O": ".###. #...# #...# #...# #...# #...# .###.",
    "P": "####. #...# #...# ####. #.... #.... #....",
    "Q": ".###. #...# #...# #...# #.#.# #..#. .##.#",
    "R": "####. #...# #...# ####. #.#.. #..#. #...#",
    "S": ".#### #.... #.... .###. ....# ....# ####.",
    "T": "##### ..#.. ..#.. ..#.. ..#.. ..#.. ..#..",
    "U": "#...# #...# #...# #...# #...# #...# .###.",
    "V": "#...# #...# #...# #...# #...# .#.#. ..#..",
    "W": "#...# #...# #...# #.#.# #.#.# ##.## #...#",
    "X": "#...# #...# .#.#. ..#.. .#.#. #...# #...#",
    "Y": "#...# #...# .#.#. ..#.. ..#.. ..#.. ..#..",
    "Z": "##### ....# ...#. ..#.. .#... #.... #####",
    "a": ".##. ...# .### #..# .###",
    "b": "#... #... ###. #..# #..# #..# ###.",
    "c": ".##. #..# #... #..# .##.",
    "d": "...# ...# .### #..# #..# #..# .###",
    "e": ".##. #..# #### #... .###",
    "f": ".## .#. ### .#. .#. .#. .#.",
    "g": ".### #..# #..# #..# .### ...# .##.",
    "h": "#... #... ###. #..# #..# #..# #..#",
    "i": "# . # # # # #",
    "ı": "# # # # #",
    "j": ".# .. .# .# .# .# .# .# #.",
    "ȷ": ".# .# .# .# .# .# #.",
    "k": "#... #... #..# #.#. ##.. #.#. #..#",
    "l": "#. #. #. #. #. #. .#",
    "m": "####. #.#.# #.#.# #.#.# #.#.#",
    "n": "###. #..# #..# #..# #..#",
    "o": ".##. #..# #..# #..# .##.",
    "p": "###. #..# #..# #..# ###. #... #...",
    "q": ".### #..# #..# #..# .### ...# ...#",
    "r": "#.# ##. #.. #.. #..",
    "s": ".### #... .##. ...# ###.",
    "t": ".#. .#. ### .#. .#. .#. .##",
    "u": "#..# #..# #..# #..# .###",
    "v": "#...# #...# #...# .#.#. ..#..",
    "w": "#.#.# #.#.# #.#.# #.#.# .#.#.",
    "x": "#..# #..# .##. #..# #..#",
    "y": "#..# #..# #..# #..# .### ...# .##.",
    "z": "#### ...# .##. #... ####",
    "ß": ".##. #..# #..# #.#. #..# #..# #.#.",
    "0": ".###. #...# #..## #.#.# ##..# #...# .###.",
    "1": "..#.. .##.. ..#.. ..#.. ..#.. ..#.. .###.",
    "2": ".###. #...# ....# ...#. ..#.. .#... #####",
    "3": ".###. #...# ....# ..##. ....# #...# .###.",
    "4": "...#. ..##. .#.#. #..#. ##### ...#. ...#.",
    "5": "##### #.... ####. ....# ....# #...# .###.",
    "6": ".###. #.... #.... ####. #...# #...# .###.",
    "7": "##### ....# ...#. ...#. ..#.. ..#.. ..#..",
    "8": ".###. #...# #...# .###. #...# #...# .###.",
    "9": ".###. #...# #...# .#### ....# ....# .###.",
    ".": "#", ",": ".# #.", ":": "# . . #", ";": ".# .. .. .# #.",
    "!": "# # # # # . #",
    "?": ".##. #..# ...# ..#. .#.. .... .#..",
    "-": "### ... ...", "–": "#### .... ....", "—": "###### ...... ......",
    "_": "#####", "+": "..#.. ..#.. ##### ..#.. ..#..", "=": "#### .... #### ....",
    "×": "#.# .#. #.#", "*": "#.# .#. #.# ... ... ...",
    "/": "..# ..# .#. .#. .#. #.. #..", "\\": "#.. #.. .#. .#. .#. ..# ..#",
    "|": "# # # # # # # #",
    "(": ".# #. #. #. #. #. .#", ")": "#. .# .# .# .# .# #.",
    "[": "## #. #. #. #. #. ##", "]": "## .# .# .# .# .# ##",
    "{": "..# .#. .#. #.. .#. .#. ..#", "}": "#.. .#. .#. ..# .#. .#. #..",
    "<": "..# .#. #.. .#. ..#", ">": "#.. .#. ..# .#. #..",
    "«": "..#..# .#..#. #..#.. .#..#. ..#..#", "»": "#..#.. .#..#. ..#..# .#..#. #..#..",
    "#": ".#.#. ##### .#.#. .#.#. ##### .#.#.",
    "%": "##..# ##.#. ..#.. .#.## #..##", "^": ".#. #.# ... ... ... ...",
    "~": ".#..# #.##. ..... .....", "`": "#. .# .. .. .. ..",
    "&": ".##.. #..#. .##.. .##.# #..#. .##.#",
    "@": ".###. #...# #.### #.#.# #.### #.... .###.",
    "$": "..#.. .#### #.... .###. ....# ####. ..#..",
    "€": "..### .#... ####. .#... ####. .#... ..###",
    "'": "# # . . . . .", "’": ".# #. .. .. .. .. ..", "‘": "#. .# .. .. .. .. ..",
    '"': "#.# #.# ... ... ... ... ...",
    "“": "#.#. .#.# .... .... .... .... ....", "”": ".#.# #.#. .... .... .... .... ....",
    "„": ".#.# #.#.", "‚": ".# #.", "…": "#.#.#", "·": "# . .", "•": "## ## .. ..",
    "°": ".#. #.# .#. ... ... ... ...",
    "→": "..#. ...# #### ...# ..#.", "←": ".#.. #... #### #... .#..",
    "↑": "..#.. .###. #.#.# ..#.. ..#..", "↓": "..#.. ..#.. #.#.# .###. ..#..",
    "♥": ".#.#. ##### ##### .###. ..#..",
    "★": "..#.. ..#.. ##### .###. .#.#. #...#",
    "�": "##### #...# #...# #...# #...# #...# #####",
}
LOW = {"g": 2, "j": 2, "ȷ": 2, "p": 2, "q": 2, "y": 2, ",": 1, ";": 1, "_": 1, "|": 1, "„": 1, "‚": 1}

MARKS = {
    "acute": ".# #.", "grave": "#. .#", "caron": "#.# .#.", "circumflex": ".#. #.#",
    "ring": ".#. #.# .#.", "diaeresis": "#.#", "dot": "#", "tilde": ".#.# #.#.",
    "double": ".#.# #.#.", "macron": "###", "breve": "#.# .#.",
}
ACCENTED = {
    "acute": [
        "AÁ", "aá", "EÉ", "eé", "IÍ", "ıí", "OÓ", "oó", "UÚ", "uú", "YÝ", "yý",
        "NŃ", "nń", "SŚ", "sś", "ZŹ", "zź", "CĆ", "cć", "LĹ", "lĺ", "RŔ", "rŕ",
    ],
    "grave": ["AÀ", "aà", "EÈ", "eè", "IÌ", "ıì", "OÒ", "oò", "UÙ", "uù"],
    "caron": ["CČ", "cč", "DĎ", "EĚ", "eě", "NŇ", "nň", "RŘ", "rř", "SŠ", "sš", "TŤ", "ZŽ", "zž"],
    "circumflex": ["AÂ", "aâ", "EÊ", "eê", "IÎ", "ıî", "OÔ", "oô", "UÛ", "uû"],
    "ring": ["UŮ", "uů", "AÅ", "aå"],
    "diaeresis": ["AÄ", "aä", "EË", "eë", "IÏ", "ıï", "OÖ", "oö", "UÜ", "uü"],
    "dot": ["ZŻ", "zż", "EĖ", "eė", "Iİ"],
    "tilde": ["AÃ", "aã", "NÑ", "nñ", "OÕ", "oõ"],
    "double": ["OŐ", "oő", "UŰ", "uű"],
    "macron": ["AĀ", "aā", "EĒ", "eē", "IĪ", "ıī", "UŪ", "uū"],
    "breve": ["AĂ", "aă", "GĞ", "gğ"],
}
# Letters with a tail below or a stroke: extra pixels as (x from the left, y).
EXTRA = {
    "ą": ("a", [(3, -1), (4, -2)]), "Ą": ("A", [(4, -1), (5, -2)]),
    "ę": ("e", [(2, -1), (3, -2)]), "Ę": ("E", [(3, -1), (4, -2)]),
    "ł": ("l", [(1, 4), (-1, 2)]), "Ł": ("L", [(1, 4), (-1, 2)]),
    "ç": ("c", [(2, -1), (1, -2)]), "Ç": ("C", [(2, -1), (1, -2)]),
    "ş": ("s", [(2, -1), (1, -2)]), "Ş": ("S", [(2, -1), (1, -2)]),
    "ø": ("o", [(1, 1), (2, 3)]), "Ø": ("O", [(1, 1), (2, 3), (3, 5)]),
    "đ": ("d", [(2, 5), (4, 5)]), "¿": ("?", []), "¡": ("!", []),
    "ď": ("d", [(5, 6), (5, 5)]), "ť": ("t", [(3, 6), (3, 5)]), "ľ": ("l", [(2, 6), (2, 5)]),
    "Ľ": ("L", [(3, 6), (3, 5)]),
}


def pixels(rows, low=0):
    rows = rows.split()
    top = len(rows) - 1 - low
    return {(x, top - y) for y, row in enumerate(rows) for x, c in enumerate(row) if c == "#"}


def shapes():
    out = {c: pixels(rows, LOW.get(c, 0)) for c, rows in GLYPHS.items()}
    for mark, pairs in ACCENTED.items():
        rows = MARKS[mark].split()
        for base, letter in pairs:
            body = out[base]
            width = max(x for x, _ in body) + 1
            left = (width - len(rows[0]) + 1) // 2
            if mark == "acute" and base in "lı":
                left = 0
            above = max(y for _, y in body) + 2
            out[letter] = body | {(x + left, y + above) for x, y in pixels(MARKS[mark])}
    for letter, (base, extra) in EXTRA.items():
        out[letter] = out[base] | set(extra)
    return out


def outline(on):
    """Closed paths around the pixels, inside on the right."""
    edges = {}
    for x, y in on:
        for (dx, dy), a, b in [
            ((0, 1), (x, y + 1), (x + 1, y + 1)),
            ((1, 0), (x + 1, y + 1), (x + 1, y)),
            ((0, -1), (x + 1, y), (x, y)),
            ((-1, 0), (x, y), (x, y + 1)),
        ]:
            if (x + dx, y + dy) not in on:
                edges.setdefault(a, []).append(b)
    while edges:
        start = next(iter(edges))
        path, at, came = [], start, None
        while True:
            ways = edges[at]
            # Where two pixels touch only at a corner, stay with the same one.
            if len(ways) > 1 and came:
                right = (came[1], -came[0])
                ways.sort(key=lambda b: (b[0] - at[0], b[1] - at[1]) != right)
            to = ways.pop(0)
            if not ways:
                del edges[at]
            step = (to[0] - at[0], to[1] - at[1])
            if step != came:
                path.append(at)
            at, came = to, step
            if at == start:
                break
        yield path


def main():
    glyphs, widths, cmap = {}, {}, {}

    def add(name, on, width):
        pen = TTGlyphPen(None)
        for path in outline(on):
            pen.moveTo((path[0][0] * PX, path[0][1] * PX))
            for x, y in path[1:]:
                pen.lineTo((x * PX, y * PX))
            pen.closePath()
        glyphs[name] = pen.glyph()
        widths[name] = (width * PX, min((x for x, _ in on), default=0) * PX)

    all_shapes = shapes()
    add(".notdef", all_shapes["�"], 6)
    add("space", set(), 3)
    cmap[ord(" ")] = cmap[0xA0] = "space"
    for letter, on in all_shapes.items():
        name = f"uni{ord(letter):04X}"
        # Digits share one width, so that counters do not jump.
        width = 6 if letter.isdigit() else max(x for x, _ in on) + 2
        add(name, on, width)
        cmap[ord(letter)] = name

    font = FontBuilder(8 * PX, isTTF=True)
    font.setupGlyphOrder(list(glyphs))
    font.setupCharacterMap(cmap)
    font.setupGlyf(glyphs)
    font.setupHorizontalMetrics(widths)
    font.setupHorizontalHeader(ascent=10 * PX, descent=-2 * PX)
    font.setupNameTable({"familyName": "Pup Pixel", "styleName": "Regular"})
    font.setupOS2(sTypoAscender=10 * PX, sTypoDescender=-2 * PX, usWinAscent=10 * PX, usWinDescent=2 * PX)
    font.setupPost()
    font.font.flavor = "woff"
    path = Path(__file__).parent.parent / "web" / "pup.woff"
    font.save(path)
    print(f"{path}: {len(glyphs)} glyphs, {path.stat().st_size} bytes")


if __name__ == "__main__":
    sys.exit(main())
