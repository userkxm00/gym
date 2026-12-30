#!/usr/bin/env python3
"""Generates the app icon set (PNG / ICO / ICNS) with zero dependencies."""
import struct, zlib, os

SIZE = 1024
BG = (7, 10, 15, 255)
ACCENT = (16, 185, 129, 255)
LIGHT = (233, 239, 247, 255)

def rounded_rect(px, size, x0, y0, x1, y1, r, color):
    for y in range(max(0, y0), min(size, y1)):
        for x in range(max(0, x0), min(size, x1)):
            dx = min(x - x0, x1 - 1 - x)
            dy = min(y - y0, y1 - 1 - y)
            if dx < r and dy < r:
                if (r - dx) ** 2 + (r - dy) ** 2 > r * r:
                    continue
            px[y][x] = color

def build(size=SIZE):
    px = [[(0, 0, 0, 0) for _ in range(size)] for _ in range(size)]
    s = size / 64.0
    rounded_rect(px, size, 0, 0, size, size, int(14 * s), BG)
    # dumbbell: two vertical plates + bar
    rounded_rect(px, size, int(14 * s), int(20 * s), int(23 * s), int(44 * s), int(3 * s), ACCENT)
    rounded_rect(px, size, int(41 * s), int(20 * s), int(50 * s), int(44 * s), int(3 * s), ACCENT)
    rounded_rect(px, size, int(23 * s), int(29 * s), int(41 * s), int(35 * s), int(2 * s), LIGHT)
    return px

def png_bytes(px, size):
    raw = b""
    for y in range(size):
        raw += b"\x00" + b"".join(struct.pack("4B", *px[y][x]) for x in range(size))
    def chunk(t, d):
        c = struct.pack(">I", len(d)) + t + d
        return c + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)
    return (b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9))
            + chunk(b"IEND", b""))

def downscale(px, size, target):
    # simple box filter
    factor = size // target
    out = []
    for y in range(target):
        row = []
        for x in range(target):
            r = g = b = a = 0
            for yy in range(factor):
                for xx in range(factor):
                    p = px[y * factor + yy][x * factor + xx]
                    r += p[0]; g += p[1]; b += p[2]; a += p[3]
            n = factor * factor
            row.append((r // n, g // n, b // n, a // n))
        out.append(row)
    return out

base = build(SIZE)
os.makedirs("apps/desktop/src-tauri/icons", exist_ok=True)
sizes = {}
for target in (32, 64, 128, 256, 512, 1024):
    img = base if target == SIZE else downscale(base, SIZE, target)
    data = png_bytes(img, target)
    sizes[target] = data

out = "apps/desktop/src-tauri/icons"
for name, t in [("32x32.png", 32), ("128x128.png", 128), ("128x128@2x.png", 256),
                ("icon.png", 512), ("Square30x30Logo.png", 32), ("Square44x44Logo.png", 64),
                ("Square71x71Logo.png", 128), ("Square150x150Logo.png", 256),
                ("Square310x310Logo.png", 512), ("StoreLogo.png", 64)]:
    open(f"{out}/{name}", "wb").write(sizes[t])

# ICO (multi-size, PNG payloads are allowed by ICO spec)
ico_sizes = [32, 64, 128, 256]
header = struct.pack("<HHH", 0, 1, len(ico_sizes))
entries, blobs, offset = b"", b"", 6 + 16 * len(ico_sizes)
for t in ico_sizes:
    data = sizes[t]
    entries += struct.pack("<BBBBHHII", t % 256, t % 256, 0, 0, 1, 32, len(data), offset)
    blobs += data
    offset += len(data)
open(f"{out}/icon.ico", "wb").write(header + entries + blobs)

# ICNS (PNG chunks)
icns_map = {b"ic07": 128, b"ic08": 256, b"ic09": 512, b"ic10": 1024, b"ic11": 32, b"ic12": 64, b"ic13": 256, b"ic14": 512}
body = b"".join(t + struct.pack(">I", len(sizes[s]) + 8) + sizes[s] for t, s in icns_map.items())
open(f"{out}/icon.icns", "wb").write(b"icns" + struct.pack(">I", len(body) + 8) + body)
print("icons written to", out)
