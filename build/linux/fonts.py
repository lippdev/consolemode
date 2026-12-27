"""Create fixed-weight Linux fonts from the two OFL sources in cm-ui.

Run with Python 3 and fontTools from the repository root. Keep the authors'
copyright and license records and give all derived faces their own family names.
"""
from pathlib import Path
import sys

from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

source = Path("crates/cm-ui/assets/fonts")
destination = Path(sys.argv[1])
destination.mkdir(parents=True, exist_ok=True)


def build(filename, family, weight, style):
    font = TTFont(source / filename, recalcTimestamp=False)
    axes = {axis.axisTag: axis.defaultValue for axis in font["fvar"].axes}
    assert "wght" in axes
    axes["wght"] = weight
    instantiateVariableFont(font, axes, inplace=True)
    assert "fvar" not in font and "glyf" in font
    if "STAT" in font:
        del font["STAT"]
    base = family.replace(" ", "") + "-" + style
    names = font["name"]
    # Prefer one family for CSS weight matching in fontdb and cosmic-text.
    replacements = {
        1: family, 2: style, 3: base + "-" + str(font["head"].fontRevision),
        4: family + " " + style, 6: base, 16: family, 17: style,
    }
    names.names = [n for n in names.names if n.nameID not in set(replacements) | {18, 20, 21, 22, 25}]
    for key, text in replacements.items():
        names.setName(text, key, 3, 1, 0x409)
        names.setName(text, key, 1, 0, 0)
    os2 = font["OS/2"]
    os2.usWeightClass = weight
    os2.fsSelection &= ~0x60
    if weight >= 700:
        os2.fsSelection |= 0x20
        font["head"].macStyle |= 1
    else:
        os2.fsSelection |= 0x40
        font["head"].macStyle &= ~1
    output = destination / f"{base}.ttf"
    font.save(output)
    fixed = TTFont(output)
    assert fixed["name"].getDebugName(1) == family and fixed["OS/2"].usWeightClass == weight
    assert fixed["name"].getDebugName(0) and len(fixed.getBestCmap()) > 200
    print(output, weight, len(fixed.getBestCmap()))


for weight, style in [(400, "Regular"), (600, "SemiBold"), (700, "Bold")]:
    build("SourceSans3-Variable.ttf", "Console Mode Text", weight, style)
build("PlusJakartaSans-Variable.ttf", "Console Mode Display", 700, "Bold")
