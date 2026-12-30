import argparse
import base64
import gzip
import json
import struct
from pathlib import Path

from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "crates/client/fonts/ubuntu_mono.json.gz"
EM = 20480
MAGIC = 0x494D5031
HEADER = 80
SPAN = 5 / 7
BASELINE_ZONE = 2
MOVE, LINE, QUAD = 0, 1, 2
CODES = [*range(0x20, 0x7F), *range(0xA1, 0x100), 0x2026, 0x20AC]


def segments(value):
    contours, points = [], []
    for name, arguments in value:
        if name == "moveTo":
            points = [(None, arguments[0])]
        elif name == "lineTo":
            points.append((None, arguments[0]))
        elif name == "qCurveTo":
            *controls, end = arguments
            for at, control in enumerate(controls):
                last = at + 1 == len(controls)
                after = end if last else tuple((a + b) / 2 for a, b in zip(control, controls[at + 1]))
                points.append((control, after))
        elif name in ("closePath", "endPath"):
            if points[0][1] != points[-1][1]:
                points.append((None, points[0][1]))
            contours.append(points)
    return contours


def reversed_contour(points):
    ends = [end for _, end in points]
    controls = [control for control, _ in points[1:]]
    return [(None, ends[-1]), *zip(reversed(controls), reversed(ends[:-1]))]


def outline(code, contours, height):
    every = [point for contour in contours for pair in contour for point in pair if point]
    left, right = min(x for x, _ in every), max(x for x, _ in every)
    bottom, top = min(y for _, y in every), max(y for _, y in every)
    scale = SPAN / max(right - left, top - bottom)
    origin = 0.5 - (left + right) / 2 * scale, 0.5 - (bottom + top) / 2 * scale
    place = lambda point: (origin[0] + point[0] * scale, origin[1] + point[1] * scale)
    commands = []
    for contour in map(reversed_contour, contours):
        start = place(contour[0][1])
        commands.append((MOVE, *start, 0, 0))
        for control, end in contour[1:]:
            commands.append((LINE, *place(end), 0, 0) if control is None else (QUAD, *place(end), *place(control)))
        commands.append((MOVE, *start, 0, 0))
    em = scale * EM_UNITS
    low, high = place((left, bottom)), place((right, top))
    head = struct.pack("<5I2f2I6f4fI", MAGIC, HEADER + 20 * len(commands), HEADER, len(commands), code, em / 1024, em, 0, 0,
                       *origin, *low, *high, 0, 0, 0, height / EM_UNITS, BASELINE_ZONE)
    return head + b"".join(struct.pack("<I4f", *command) for command in commands)


parser = argparse.ArgumentParser(description="Writes Ubuntu Mono as the text engine reads its fonts")
parser.add_argument("font", type=Path)
font = TTFont(parser.parse_args().font)
EM_UNITS = font["head"].unitsPerEm
names, shapes = font.getBestCmap(), font.getGlyphSet()
native, metrics = [], []
for code in CODES:
    pen = DecomposingRecordingPen(shapes)
    shapes[names[code]].draw(pen)
    contours = segments(pen.value)
    advance = round(shapes[names[code]].width * EM / EM_UNITS)
    metrics.append({"code": code, "advance": advance, "hasInk": bool(contours)})
    if contours:
        glyph = outline(code, contours, font["OS/2"].sxHeight)
        native.append({"codepoint": code, "imp1Base64": base64.b64encode(glyph).decode()})
bundle = {
    "schemaVersion": 1,
    "format": "air32-native-font-bundle-v1",
    "fontKey": "UbuntuMono-R",
    "nativeProfile": {"glyphs": native},
    "swfFont": {
        "emSquare": EM,
        "metrics": {"ascent": round(font["hhea"].ascent * EM / EM_UNITS), "descent": round(-font["hhea"].descent * EM / EM_UNITS)},
        "alignmentZones": {"csmTableHint": 1},
        "flags": {"italic": False},
        "glyphs": metrics,
        "kerning": [],
    },
}
OUT.parent.mkdir(exist_ok=True)
OUT.write_bytes(gzip.compress(json.dumps(bundle, separators=(",", ":")).encode(), 9, mtime=0))
print(f"{OUT.relative_to(ROOT)}: {len(native)} glyphs, {OUT.stat().st_size // 1024} KB")
