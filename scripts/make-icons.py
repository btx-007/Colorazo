"""Writes Colorazo's icon files to packaging/icons (PNG 128/256/512 and a Windows .ico with 16-256 px).

The picture is the same colour wheel the app draws at run time (`colorazo-app/src/tray.rs`, `icon_rgba`):
hue around the centre, white in the middle, a light grey rim. Standard library only (no imaging package).
Run: python scripts/make-icons.py
"""
import math
import os
import struct
import zlib


def hue_rgb(h, sat):
    def f(n):
        k = (n + h / 60.0) % 6.0
        return 1.0 - min(max(min(k, 4.0 - k), 0.0), 1.0)
    return [round((1.0 - sat + sat * v) * 255.0) for v in (f(5.0), f(3.0), f(1.0))]


def icon_rgba(size):
    px = bytearray()
    c = size / 2.0
    r = c - 0.5
    rim = max(size / 14.0, 1.5)
    for y in range(size):
        for x in range(size):
            dx, dy = x + 0.5 - c, y + 0.5 - c
            d = math.hypot(dx, dy)
            cover = min(max(r - d + 0.5, 0.0), 1.0)
            if d > r - rim:
                rgb = [200, 200, 205]
            else:
                hue = (math.degrees(math.atan2(dy, dx)) + 360.0) % 360.0
                rgb = hue_rgb(hue, min(max(d / (r - rim), 0.0), 1.0))
            px += bytes(rgb + [round(cover * 255.0)])
    return bytes(px)


def png(size):
    raw = icon_rgba(size)
    rows = b"".join(b"\0" + raw[y * size * 4:(y + 1) * size * 4] for y in range(size))

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))


def ico(sizes):
    images = [png(s) for s in sizes]
    out = struct.pack("<HHH", 0, 1, len(sizes))
    offset = 6 + 16 * len(sizes)
    for s, data in zip(sizes, images):
        out += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    return out + b"".join(images)


here = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "packaging", "icons")
os.makedirs(here, exist_ok=True)
for s in (128, 256, 512):
    with open(os.path.join(here, f"colorazo-{s}.png"), "wb") as f:
        f.write(png(s))
with open(os.path.join(here, "colorazo.ico"), "wb") as f:
    f.write(ico([16, 24, 32, 48, 64, 128, 256]))
print("icons written to", os.path.normpath(here))
