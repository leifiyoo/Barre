"""Cuts the outlines of B, A, R, E and @ into triangles for the front page.

Run it only when the font changes: pip install fonttools brotli mapbox_earcut numpy
"""
import json
from pathlib import Path

import mapbox_earcut as earcut
import numpy as np
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.ttLib import TTFont

here = Path(__file__).parent
font = TTFont(here / "static/fonts/special-gothic-expanded-one.woff2")
glyphs, names, unit = font.getGlyphSet(), font.getBestCmap(), font["OS/2"].sCapHeight


def rings(sign, steps=7):
    pen = DecomposingRecordingPen(glyphs)
    glyphs[names[ord(sign)]].draw(pen)
    out, ring = [], []
    for kind, points in pen.value:
        if kind == "moveTo":
            ring = [points[0]]
        elif kind == "lineTo":
            ring.append(points[0])
        elif kind == "qCurveTo":
            start = ring[-1]
            for i, control in enumerate(points[:-1]):
                last = i == len(points) - 2
                end = points[-1] if last else tuple((a + b) / 2 for a, b in zip(control, points[i + 1]))
                for s in range(1, steps + 1):
                    t = s / steps
                    ring.append(tuple((1 - t) ** 2 * a + 2 * t * (1 - t) * b + t * t * c for a, b, c in zip(start, control, end)))
                start = end
        elif kind == "curveTo":
            a, (b, c, d) = ring[-1], points
            for s in range(1, steps + 1):
                t = s / steps
                ring.append(tuple((1 - t) ** 3 * w + 3 * t * (1 - t) ** 2 * x + 3 * t * t * (1 - t) * y + t**3 * z for w, x, y, z in zip(a, b, c, d)))
        elif kind in ("closePath", "endPath"):
            if ring[0] == ring[-1]:
                ring.pop()
            out.append(ring)
    return out


area = lambda r: sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(r, r[1:] + r[:1])) / 2


def cut(sign):
    found = sorted(rings(sign), key=lambda r: -abs(area(r)))
    outer, holes = found[0], found[1:]
    outer = outer if area(outer) > 0 else outer[::-1]
    holes = [h if area(h) < 0 else h[::-1] for h in holes]
    middle = (min(p[0] for p in outer) + max(p[0] for p in outer)) / 2
    shapes = [[(round((x - middle) / unit, 3), round(y / unit, 3)) for x, y in r] for r in [outer, *holes]]
    points = np.array([p for r in shapes for p in r], dtype=np.float64)
    ends = np.cumsum([len(r) for r in shapes]).astype(np.uint32)
    faces = [points[i].tolist() for i in earcut.triangulate_float64(points, ends)]
    for i in range(0, len(faces), 3):
        a, b, c = faces[i : i + 3]
        if (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) < 0:
            faces[i + 1], faces[i + 2] = c, b
    edges = [[*a, *b] for r in shapes for a, b in zip(r, r[1:] + r[:1])]
    return {"faces": faces, "edges": edges}


(here / "src/world/glyphs.json").write_text(json.dumps({s: cut(s) for s in "BARE@"}, separators=(",", ":")))
