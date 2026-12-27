"""Build the native icon subset from the same Iconify packages as desktop/bun.lock.

Run with Python fontTools and three npm tarballs: @iconify-json/ph,
@iconify-json/simple-icons, and @phosphor-icons/core (for its MIT notice).
The PUA assignments live in native/src/icons.rs.
"""

import json
from pathlib import Path
import re
import sys
import tarfile
from xml.etree import ElementTree

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.svgLib.path import parse_path

NATIVE = Path(__file__).resolve().parents[1] / "native"
EM = 1024
ASCENT = 896
OVERRIDES = {
    "funnel": "funnel-simple",
    "wave-sine": "waves",
}


def icon_set(path):
    with tarfile.open(path) as archive:
        return json.load(archive.extractfile("package/icons.json"))


def glyph_for(data, name):
    item = data["icons"][name]
    width = item.get("width", data["width"])
    height = item.get("height", data["height"])
    scale = EM / max(width, height)
    x = (EM - width * scale) / 2
    y = ASCENT - (EM - height * scale) / 2
    outlines = TTGlyphPen(None)
    pen = TransformPen(Cu2QuPen(outlines, max_err=0.6), (scale, 0, 0, -scale, x, y))
    for element in ElementTree.fromstring(f"<svg>{item['body']}</svg>"):
        if element.tag != "path":
            raise ValueError(f"{name} has an unsupported shape: {element.tag}")
        parse_path(element.attrib["d"], pen)
    return outlines.glyph()


def main():
    phosphor_path, brands_path, core_path = sys.argv[1:]
    phosphor, brands = icon_set(phosphor_path), icon_set(brands_path)
    with tarfile.open(core_path) as archive:
        license_text = archive.extractfile("package/LICENSE").read().decode("utf-8")
    symbols = (NATIVE / "src/icons.rs").read_text(encoding="utf-8")
    glyphs = {".notdef": TTGlyphPen(None).glyph()}
    cmap = {}
    for symbol, code in re.findall(r'pub const (\w+): &str = "\\u\{([\da-f]+)\}";', symbols):
        key = symbol.lower().replace("_", "-")
        name = OVERRIDES.get(key, key)
        glyphs[key] = glyph_for(brands if key == "discord" else phosphor, name)
        cmap[int(code, 16)] = key
    builder = FontBuilder(EM, isTTF=True)
    builder.setupGlyphOrder(list(glyphs))
    builder.setupCharacterMap(cmap)
    builder.setupGlyf(glyphs)
    builder.setupHorizontalMetrics(
        {name: (EM, getattr(glyph, "xMin", 0)) for name, glyph in glyphs.items()}
    )
    builder.setupHorizontalHeader(ascent=ASCENT, descent=ASCENT - EM)
    builder.setupNameTable({
        "familyName": "Mashiro Icons",
        "styleName": "Regular",
        "uniqueFontIdentifier": "Mashiro Icons Regular",
        "fullName": "Mashiro Icons Regular",
        "psName": "MashiroIcons-Regular",
        "description": "Phosphor Icons (MIT) and the Discord mark from Simple Icons (CC0).",
        13: license_text,
        14: "https://github.com/phosphor-icons/core/blob/main/LICENSE; https://simpleicons.org",
    })
    builder.setupOS2(sTypoAscender=ASCENT, sTypoDescender=ASCENT - EM, usWinAscent=ASCENT, usWinDescent=EM - ASCENT)
    builder.setupPost()
    builder.save(NATIVE / "fonts/icons.ttf")


if __name__ == "__main__":
    main()
