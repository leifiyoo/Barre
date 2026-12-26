#!/usr/bin/env python3
"""Draws every icon of Barre from one outline. Run it after a change here and commit
what it writes. Needs Python with numpy and Pillow.

The icon of macOS 26 comes from packaging/icon/barre.icon, see docs/release.md."""

import io
import math
import struct
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
APP = ROOT / "crates/app/assets"
UNIX = ROOT / "packaging/unix"
LAYERS = ROOT / "packaging/icon/barre.icon/Assets"

# Evening blue, from dark to light.
GROUND = ("#10151d", "#1c2836", "#2f4358")
DOT = "#0074d4"
FINE = 8  # Edges are drawn this much larger and scaled down.

# Up to 48 px every edge sits on a whole pixel, and the mark takes more of the tile.
# Size: left, top, width, height, lean, notch, corner, all in pixels.
SMALL = {
    16: (2, 4, 12, 8, 2, 3, 0.7),
    20: (3, 5, 14, 10, 2.5, 4, 0.8),
    24: (4, 6, 16, 12, 3, 5, 0.9),
    32: (6, 9, 20, 14, 4, 6, 1.1),
    40: (8, 11, 24, 17, 4.75, 7, 1.3),
    48: (10, 14, 28, 20, 5.5, 8.5, 1.5),
}


def corners(left, top, width, height, lean, notch):
    """A sheet that leans to the right, with the notch of an open letter."""
    right, bottom = left + width, top + height
    middle = (left + lean + right) / 2 - lean * notch / height
    return [
        (left + lean, top), (middle, top + notch), (right, top),
        (right - lean, bottom), (left, bottom),
    ]


def rounded(points, radius):
    """Per corner: where the arc begins, where it ends, its center, whether it turns right."""
    arcs = []
    for at, point in enumerate(points):
        sides = []
        for other in (points[at - 1], points[(at + 1) % len(points)]):
            x, y = other[0] - point[0], other[1] - point[1]
            sides.append((x / math.hypot(x, y), y / math.hypot(x, y)))
        (ax, ay), (bx, by) = sides
        half = math.acos(ax * bx + ay * by) / 2
        start, end = ((point[0] + x * radius / math.tan(half), point[1] + y * radius / math.tan(half))
                      for x, y in sides)
        far = radius / math.sin(half) / math.hypot(ax + bx, ay + by)
        center = point[0] + (ax + bx) * far, point[1] + (ay + by) * far
        arcs.append((start, end, center, ax * by - ay * bx < 0))
    return arcs


def mark(left, top, width, height, lean, notch, radius):
    """The arcs of the mark. The sharper left tip loses more to its round end, so each tip
    grows until both reach the top."""
    points = corners(left, top, width, height, lean, notch)
    for _ in range(12):
        arcs = rounded(points, radius)
        for tip in (0, 2):
            low = arcs[tip][2][1] - radius - top
            points[tip] = points[tip][0] + low * lean / height, points[tip][1] - low
    return rounded(points, radius)


def path(arcs, radius):
    parts = []
    for at, (start, end, _, right) in enumerate(arcs):
        parts.append(f"{'L' if at else 'M'}{start[0]:.2f} {start[1]:.2f}"
                     f"A{radius:.2f} {radius:.2f} 0 0 {int(right)} {end[0]:.2f} {end[1]:.2f}")
    return "".join(parts) + "Z"


def polygon(arcs):
    points = []
    for start, end, (x, y), _ in arcs:
        a, b = (math.atan2(p[1] - y, p[0] - x) for p in (start, end))
        turn = (b - a + math.pi) % (2 * math.pi) - math.pi
        radius = math.hypot(start[0] - x, start[1] - y)
        points += [(x + radius * math.cos(a + turn * k / 24), y + radius * math.sin(a + turn * k / 24))
                   for k in range(25)]
    return points


def centered(size, width):
    """The mark in the middle of a square. Its weight sits low, so it moves up halfway."""
    unit = width / 56
    arcs = mark(0, 0, 56 * unit, 40 * unit, 11 * unit, 16.5 * unit, 3 * unit)
    x, y = np.array(polygon(arcs)).T
    twice = x * np.roll(y, -1) - np.roll(x, -1) * y
    weight = [((v + np.roll(v, -1)) * twice).sum() / (3 * twice.sum()) for v in (x, y)]
    middle = [(v.max() + v.min()) / 2 for v in (x, y)]
    left, top = (size / 2 - (m + w) / 2 for m, w in zip(middle, weight))
    return mark(left, top, 56 * unit, 40 * unit, 11 * unit, 16.5 * unit, 3 * unit), 3 * unit


def mask(size, draw):
    """What `draw` paints at the fine size, scaled down to a soft edge."""
    fine = 4 if size > 256 else FINE
    image = Image.new("L", (size * fine, size * fine))
    draw(ImageDraw.Draw(image), fine)
    return image.resize((size, size), Image.BOX)


def ground(size=1024):
    """A quiet gradient that bends a little, with grain."""
    chance = np.random.default_rng(12)

    def soft(cells):
        noise = Image.fromarray(chance.standard_normal((cells, cells)).astype(np.float32))
        return np.asarray(noise.resize((size, size), Image.BICUBIC))

    y, x = np.mgrid[0:size, 0:size] / size
    along = y * 0.86 - x * 0.5 + 0.1 * soft(4) + 0.03 * soft(9)
    along = (along - along.min()) / np.ptp(along)
    stops = np.array([[int(stop[i:i + 2], 16) for i in (1, 3, 5)] for stop in GROUND])
    colors = np.stack([np.interp(along, (0, 0.5, 1), stops[:, i]) for i in range(3)], 2)
    colors += chance.standard_normal((size, size, 1)) * 5
    return Image.fromarray(colors.clip(0, 255).astype(np.uint8))


def tile(size, back, unread=False):
    """The icon with its own round corners, for Windows and Linux."""
    if size in SMALL:
        arcs = mark(*SMALL[size])
    else:
        arcs, _ = centered(size, size * 0.47)
    image = back.resize((size, size), Image.LANCZOS)
    points = polygon(arcs)
    if unread:
        # Out of the way of the dot, by whole pixels.
        points = [(x - round(size / 16), y + round(size / 10)) for x, y in points]
    # Pillow counts from the middle of a pixel, hence the half.
    image.paste("#fff", mask=mask(
        size, lambda draw, k: draw.polygon([(x * k - 0.5, y * k - 0.5) for x, y in points], 255)))
    shape = mask(size, lambda draw, k: draw.rounded_rectangle((0, 0, size * k - 1, size * k - 1), size * k * 0.225, 255))
    if unread:
        radius = size * 0.2

        def round_at(extra):
            reach = radius + extra
            box = size - radius - reach, radius - reach, size - radius + reach, radius + reach
            return mask(size, lambda draw, k: draw.ellipse([v * k - 0.5 for v in box], 255))

        shape = ImageChops.subtract(shape, round_at(size * 0.06))
        image.paste(DOT, mask=round_at(0))
        shape = ImageChops.lighter(shape, round_at(0))
    image.putalpha(shape)
    return image


def ico(images):
    """Bitmaps up to 64 px, which the tray of Linux reads as well, and a PNG for 256."""
    head, body = b"", b""
    for image in images:
        size = image.width
        if size < 256:
            pixels = np.asarray(image)[::-1, :, [2, 1, 0, 3]].tobytes()
            row = (size + 31) // 32 * 4
            data = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, 0, 0, 0, 0, 0) + pixels + bytes(row * size)
        else:
            data = png(image)
        head += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), 6 + 16 * len(images) + len(body))
        body += data
    return struct.pack("<HHH", 0, 1, len(images)) + head + body


def png(image):
    file = io.BytesIO()
    image.save(file, "PNG", optimize=True)
    return file.getvalue()


def svg(size, width):
    arcs, radius = centered(size, width)
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {size} {size}">'
            f'<path fill="#fff" d="{path(arcs, radius)}"/></svg>\n')


def main():
    back = ground()
    sizes = (*SMALL, 64, 256)
    (APP / "barre.ico").write_bytes(ico([tile(size, back) for size in sizes]))
    (APP / "barre-unread.ico").write_bytes(ico([tile(size, back, unread=True) for size in sizes]))
    (APP / "icons/mark.svg").write_text(svg(64, 52).replace("#fff", "#000"))
    for size in (48, 256, 512):
        (UNIX / f"barre-{size}.png").write_bytes(png(tile(size, back)))
    LAYERS.mkdir(parents=True, exist_ok=True)
    (LAYERS / "mark.svg").write_text(svg(1024, 1024 * 0.5))
    (LAYERS / "ground.png").write_bytes(png(back))


if __name__ == "__main__":
    main()
