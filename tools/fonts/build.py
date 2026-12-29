"""Temaların yazı tiplerini açık lisanslı kaynaklardan üretir.
Builds the fonts of the themes from openly licensed sources.

Her aile bir Latin ve bir Arapça kaynaktan birleşir. Rakamlar eşit genişliğe getirilir; alt alta
yazılan tutarlar hizalı durur. Gereken bir harf eksikse dosya yazılmaz. Kaynaklar tek bir
sürüme sabittir; aynı betik hep aynı dosyaları üretir.
Each family joins one Latin and one Arabic source. Digits get equal width, so amounts written under
each other line up. If a needed letter is missing the file is not written. The sources are pinned to
one version; the same script always builds the same files.

Gerekenler: Python ile fonttools ve brotli paketleri
Needed:     Python with the fonttools and brotli packages
Kullanım:   python tools/fonts/build.py <kaynakların indirileceği klasör>
Usage:      python tools/fonts/build.py <folder to download the sources into>
"""

import sys
import tempfile
import urllib.parse
import urllib.request
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
from typing import NamedTuple

from fontTools import subset
from fontTools.merge import Merger
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.scaleUpem import scale_upem
from fontTools.varLib.instancer import instantiateVariableFont

GOOGLE = "https://raw.githubusercontent.com/google/fonts/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/"
# Noto'nun bu sürümü Apache lisanslıdır; sonrakilerin lisansı Heros ile aynı dosyada birleşemez.
# This version of Noto has the Apache license; the license of later ones cannot be combined with
# Heros in one file.
KUFI = "https://raw.githubusercontent.com/notofonts/noto-fonts/v2015-06-30/unhinted/NotoKufiArabic-"
HEROS = "https://mirrors.ctan.org/fonts/tex-gyre/opentype/texgyreheros-"
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "src/turevia-fonts/fonts"
VERSION = "1.000"
# Dosyaya yazılan sabit saat; üretildiği an dosyayı değiştirmez.
# The fixed time written into the file; the moment of building does not change the file.
CLOCK = 3_800_000_000
EM = 2000
# Bütün ailelerde aynıdır; tema değişince satırlar kaymaz.
# It is the same in all families; lines do not shift when the theme changes.
ASCENT, DESCENT = round(0.96 * EM), round(0.30 * EM)



class Source(NamedTuple):
    """Bir kaynağın normal ve vurgulu hâli. Tek dosyada bütün kalınlıklar varsa ikisi aynıdır.
    The regular and emphasized files of a source. Both are the same if one file has all weights."""

    regular: str
    strong: str
    weight: int = 600


def variable(path: str, weight: int = 600) -> Source:
    return Source(GOOGLE + path, GOOGLE + path, weight)


# Heros'un yarı kalını yoktur; vurgu, tasarımcısının çizdiği kalınla yazılır.
# Heros has no semibold; emphasis is written with the bold its designer drew.
SANS = "Turevia Sans"
FAMILIES = {
    SANS: (
        Source(HEROS + "regular.otf", HEROS + "bold.otf"),
        Source(KUFI + "Regular.ttf", KUFI + "Bold.ttf"),
    ),
    "Turevia Serif": (
        variable("sourceserif4/SourceSerif4[opsz,wght].ttf"),
        variable("notonaskharabic/NotoNaskhArabic[wght].ttf"),
    ),
}
SANS_NOTICES = [
    "Copyright 2006, 2009 B. Jackowski and J.M. Nowacki (TeX Gyre Heros 2.004)",
    "Copyright 2010 Google Inc. (Noto Kufi Arabic 1.02)",
]
SANS_LICENSE = """{notices}

Turevia Sans is a modified font made by the Turevia project from the two fonts above. It is not
the original version of either font; report problems with it to the Turevia project only.

1. Latin letters, digits and signs come from TeX Gyre Heros, released under the GUST Font License,
   which is the LaTeX Project Public License, version 1.3c or later. This part stays under it.
   The unmodified original: https://ctan.org/pkg/tex-gyre-heros
2. Arabic letters and digits come from Noto Kufi Arabic, licensed under the Apache License 2.0.
   The unmodified original:
   https://github.com/notofonts/noto-fonts/tree/v2015-06-30/unhinted

Changes: the fonts were merged, renamed, reduced to the characters used by the interface and
converted to TrueType outlines; the bold weight is offered as the semibold; the Turkish lira sign
was drawn; Arabic and Persian digits were given equal widths; the line height, the hinting and
the optional typographic features were changed or removed. The changes can be repeated with
tools/fonts/build.py in https://github.com/atifdag/turevia

"""
SANS_TEXTS = [
    "https://www.gust.org.pl/projects/e-foundry/licenses/GUST-FONT-LICENSE.txt",
    "https://www.latex-project.org/lppl/lppl-1-3c.txt",
]

LATIN = [
    *range(0x20, 0x370),
    *range(0x1E00, 0x1F00),
    *range(0x2010, 0x2060),
    *range(0x20A0, 0x20C1),
    *range(0x2100, 0x2300),
]
ARABIC = [*range(0x600, 0x700), *range(0x750, 0x780), 0xFDFC]
LATIN_RULES = ["ccmp", "kern", "locl", "mark", "mkmk"]
ARABIC_RULES = [*LATIN_RULES, "calt", "fina", "init", "isol", "medi", "rlig"]

NEEDED = {
    "Türkçe": "abcçdefgğhıijklmnoöprsştuüvyzABCÇDEFGĞHIİJKLMNOÖPRSŞTUÜVYZâîûÂÎÛqwxQWX₺",
    "Avrupa dilleri": "àáãäåæèéêëìíïñòóôõøœùúýÿßčćđšžąęłńśźżőűěřťůșțāēīūÀÁÄÅÆÈÉÊÑÒÓÔÕØŒÙÚŠŽ",
    "İşaretler": " !\"#%&'()*+,-./:;=?@[\\]_{|}~<>$€£©®°±×÷·•…–—‘’“”„‹›«»§−²³¹½",
    "Arapça": "ءآأؤإئابةتثجحخدذرزسشصضطظعغفقكلمنهوىيـ،؛؟٪٫٬\u064b\u064c\u064d\u064e\u064f\u0650\u0651\u0652",
    "Farsça": "پچژگکی",
}
DIGITS = ["0123456789", "٠١٢٣٤٥٦٧٨٩", "۰۱۲۳۴۵۶۷۸۹"]


def download(folder: Path, url: str) -> Path:
    file = folder / "-".join(url.rsplit("/", 2)[1:])
    if not file.exists():
        with urllib.request.urlopen(urllib.parse.quote(url, safe=":/")) as answer:
            file.write_bytes(answer.read())
    return file


def substitutions(font: TTFont, tag: str) -> dict[str, str]:
    """Bir yazım kuralının bire bir harf değişimleri.
    The one-to-one letter replacements of a writing rule."""
    found = {}
    if "GSUB" in font:
        table = font["GSUB"].table
        for record in table.FeatureList.FeatureRecord:
            if record.FeatureTag == tag:
                for index in record.Feature.LookupListIndex:
                    for sub in table.LookupList.Lookup[index].SubTable:
                        found.update(getattr(getattr(sub, "ExtSubTable", sub), "mapping", {}))
    return found


def load(file: Path, weight: int, codes: list[int], rules: list[str]) -> TTFont:
    """Kaynağın istenen kalınlıktaki, yalnız verilen karakterleri taşıyan hâli.
    The source at the wanted weight, with only the given characters."""
    font = TTFont(file)
    if "fvar" in font:
        axes = {axis.axisTag: axis.defaultValue for axis in font["fvar"].axes}
        font = instantiateVariableFont(font, axes | {"wght": weight})

    tabular = substitutions(font, "tnum")
    for table in font["cmap"].tables:
        for code in map(ord, "".join(DIGITS)):
            if (name := table.cmap.get(code)) in tabular:
                table.cmap[code] = tabular[name]

    options = subset.Options(glyph_names=True, notdef_outline=True, hinting=False)
    options.layout_features = rules
    options.drop_tables += ["STAT", "MVAR", "HVAR", "avar", "DSIG", "meta"]
    tool = subset.Subsetter(options)
    tool.populate(unicodes=codes)
    tool.subset(font)
    if "CFF " in font:
        to_truetype(font)
    scale_upem(font, EM)
    return font


def to_truetype(font: TTFont) -> None:
    """Üçüncü dereceden eğrili çizimleri TTF'in eğrilerine çevirir.
    Turns drawings with cubic curves into the curves of TTF."""
    drawings, order = font.getGlyphSet(), font.getGlyphOrder()
    table = newTable("glyf")
    table.glyphOrder, table.glyphs = order, {}
    for name in order:
        pen = TTGlyphPen(drawings)
        drawings[name].draw(Cu2QuPen(pen, font["head"].unitsPerEm / 2000, reverse_direction=True))
        table.glyphs[name] = pen.glyph()
    font["loca"], font["glyf"] = newTable("loca"), table
    for name in order:
        table.glyphs[name].recalcBounds(table)
        font["hmtx"][name] = (font["hmtx"][name][0], getattr(table.glyphs[name], "xMin", 0))
    del font["CFF "]
    font["maxp"].tableVersion = 0x00010000
    for key in (
        "maxZones maxTwilightPoints maxStorage maxFunctionDefs maxInstructionDefs maxStackElements "
        "maxSizeOfInstructions maxPoints maxContours maxCompositePoints maxCompositeContours "
        "maxComponentElements maxComponentDepth"
    ).split():
        setattr(font["maxp"], key, 1 if key == "maxZones" else 0)
    post = font["post"]
    post.formatType, post.extraNames, post.mapping, post.glyphOrder = 2.0, [], {}, order
    font.sfntVersion = "\0\1\0\0"


def add_lira(font: TTFont, bold: bool) -> None:
    """₺ işaretini rakamların genişliğinde ve yüksekliğinde çizer.
    Draws the ₺ sign with the width and height of the digits."""
    cmap, order = font.getBestCmap(), font.getGlyphOrder()
    zero = font["glyf"][cmap[ord("0")]]
    width, height = font["hmtx"][cmap[ord("0")]][0], zero.yMax
    stem, bar = (0.25, 0.145) if bold else (0.15, 0.093)
    stem, bar = stem * width, bar * height
    left, right = 0.27 * width, 0.95 * width
    arm = 0.45 * height

    pen = TTGlyphPen(None)
    # Dik gövde ve sağa, yukarı kıvrılan alt kol.
    # The upright stem and the lower arm that curves right and up.
    pen.moveTo((left, height))
    pen.lineTo((left + stem, height))
    pen.lineTo((left + stem, bar))
    pen.qCurveTo((right - stem, bar), (right - stem, arm))
    pen.lineTo((right, arm))
    pen.qCurveTo((right, 0), (left + stem, 0))
    pen.lineTo((left, 0))
    pen.closePath()
    for y in (0.36 * height, 0.36 * height + 1.85 * bar):
        pen.moveTo((0.04 * width, y + bar))
        pen.lineTo((0.72 * width, y + bar + 0.21 * height))
        pen.lineTo((0.72 * width, y + 0.21 * height))
        pen.lineTo((0.04 * width, y))
        pen.closePath()
    glyph = pen.glyph()
    glyph.coordinates.toInt()
    # Parçalar üst üste biner.
    # The parts overlap.
    glyph.flags[0] |= 0x40

    name = "uni20BA"
    font.setGlyphOrder([*order, name])
    font["glyf"].glyphs[name] = glyph
    font["glyf"].glyphOrder = font["post"].glyphOrder = font.getGlyphOrder()
    glyph.recalcBounds(font["glyf"])
    font["hmtx"][name] = (width, glyph.xMin)
    for table in font["cmap"].tables:
        if table.isUnicode():
            table.cmap[0x20BA] = name


def level_digits(font: TTFont) -> None:
    """Genişliği farklı rakamları en genişinin genişliğinde ortalar.
    Centers digits of different width in the width of the widest."""
    cmap, metrics, glyphs = font.getBestCmap(), font["hmtx"], font["glyf"]
    for digits in DIGITS:
        names = {cmap[ord(digit)] for digit in digits if ord(digit) in cmap}
        width = max((metrics[name][0] for name in names), default=0)
        for name in names:
            shift, glyph = (width - metrics[name][0]) // 2, glyphs[name]
            if glyph.isComposite():
                for component in glyph.components:
                    component.x += shift
            elif glyph.numberOfContours:
                glyph.coordinates.translate((shift, 0))
            glyph.recalcBounds(glyphs)
            metrics[name] = (width, getattr(glyph, "xMin", 0))


def merge(parts: list[TTFont]) -> TTFont:
    if len(parts) == 1:
        return parts[0]
    with tempfile.TemporaryDirectory() as folder:
        files = []
        for index, part in enumerate(parts):
            files.append(f"{folder}/{index}.ttf")
            part.save(files[-1])
        return Merger().merge(files)


def describe(font: TTFont, name: str, style: str, notice: str) -> None:
    """Aile adını, kalınlığı, lisansı ve satır yüksekliğini yazar.
    Writes the family name, the weight, the license and the line height."""
    regular = style == "Regular"
    license_name = "GUST Font License (LPPL 1.3c) and Apache License 2.0" if name == SANS else "SIL Open Font License 1.1"
    texts = {
        0: notice,
        1: name if regular else f"{name} {style}",
        2: "Regular",
        3: f"{name}-{style};{VERSION}",
        4: f"{name} {style}",
        5: f"Version {VERSION}",
        6: f"{name.replace(' ', '')}-{style}",
        10: "Modified by the Turevia project; this is not the original version of the source fonts.",
        13: f"{license_name}. The full text comes with the font.",
        16: name,
        17: style,
    }
    font["name"].names = []
    for number, text in texts.items():
        font["name"].setName(text, number, 3, 1, 0x409)

    os2, hhea, head, glyphs = font["OS/2"], font["hhea"], font["head"], font["glyf"]
    drawn = [g for g in map(glyphs.__getitem__, font.getGlyphOrder()) if g.numberOfContours]
    os2.version = max(os2.version, 4)
    os2.usWeightClass, os2.fsType, os2.fsSelection = 400 if regular else 600, 0, 0x40 | 1 << 7
    hhea.ascent, hhea.descent, hhea.lineGap = ASCENT, -DESCENT, 0
    os2.sTypoAscender, os2.sTypoDescender, os2.sTypoLineGap = ASCENT, -DESCENT, 0
    os2.usWinAscent = max(ASCENT, *(glyph.yMax for glyph in drawn))
    os2.usWinDescent = max(DESCENT, *(-glyph.yMin for glyph in drawn))
    head.macStyle = 0
    head.created = head.modified = CLOCK
    font.recalcTimestamp = False


def check(font: TTFont) -> list[str]:
    cmap, problems = font.getBestCmap(), []
    for group, text in {**NEEDED, "Rakamlar": "".join(DIGITS)}.items():
        if missing := [c for c in text if ord(c) not in cmap]:
            problems.append(f"{group}: {' '.join(f'{c} (U+{ord(c):04X})' for c in missing)} yok")
    for digits in DIGITS:
        if len({font["hmtx"][cmap[ord(c)]][0] for c in digits if ord(c) in cmap}) != 1:
            problems.append(f"rakamların genişliği farklı: {digits}")
    for form in ("init", "medi", "fina"):
        if not substitutions(font, form):
            problems.append(f"Arapça harflerin {form} biçimi yok")
    return problems


def build(folder: Path, name: str, style: str, notice: str) -> list[str]:
    """Bir ailenin tek kalınlığını yazar; eksiği varsa yazmadan söyler.
    Writes one weight of a family; if something is missing it says so and writes nothing."""
    regular = style == "Regular"
    parts, have = [], set()
    for source, codes, rules in zip(
        FAMILIES[name], (LATIN, ARABIC), (LATIN_RULES, ARABIC_RULES), strict=True
    ):
        file = download(folder, source.regular if regular else source.strong)
        wanted = [code for code in codes if code not in have]
        part = load(file, 400 if regular else source.weight, wanted, rules)
        if name == SANS and not parts:
            add_lira(part, bold=not regular)
        parts.append(part)
        have |= set(part.getBestCmap())

    font = merge(parts)
    level_digits(font)
    describe(font, name, style, notice)
    if problems := check(font):
        return [f"{name} {style}: {problem}" for problem in problems]
    for ending, flavor in (("ttf", None), ("woff2", "woff2")):
        font.flavor = flavor
        font.save(OUT / f"{name.replace(' ', '')}-{style}.{ending}")
    return []


def write_license(folder: Path, name: str) -> str:
    """Ailenin lisans dosyasını yazar, yazı tipine konacak telif satırını döndürür.
    Writes the license file of the family and returns the copyright line to put into the font."""

    def read(url: str) -> str:
        return download(folder, url).read_text(encoding="utf-8").replace("\r\n", "\n")

    if name == SANS:
        notices = SANS_NOTICES
        texts = [read(url) for url in SANS_TEXTS]
        texts.append((ROOT / "LICENSE-APACHE").read_text(encoding="utf-8"))
        text = SANS_LICENSE.format(notices="\n".join(notices))
        text += ("\n" + "=" * 72 + "\n\n").join(["", *texts])
    else:
        originals = [read(source.regular.rsplit("/", 1)[0] + "/OFL.txt") for source in FAMILIES[name]]
        notices = [original.split("\n", 1)[0].strip() for original in originals]
        text = "\n".join([*notices, "Modified by the Turevia project from the fonts above."])
        text += "\n" + originals[0].split("\n", 1)[1]
    file = OUT / f"{name.replace(' ', '')}-LICENSE.txt"
    file.write_text(text, encoding="utf-8", newline="\n")
    return ". ".join(notices)


def main() -> int:
    folder = Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    OUT.mkdir(parents=True, exist_ok=True)
    with ProcessPoolExecutor(max_workers=4) as pool:
        jobs = []
        for name, sources in FAMILIES.items():
            notice = write_license(folder, name)
            for url in {url for source in sources for url in source[:2]}:
                download(folder, url)
            jobs += [pool.submit(build, folder, name, style, notice) for style in ("Regular", "SemiBold")]
        problems = [problem for job in jobs for problem in job.result()]
    if problems:
        print(*problems, sep="\n", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
