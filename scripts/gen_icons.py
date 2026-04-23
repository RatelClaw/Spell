#!/usr/bin/env python3
"""
Generate Spell app icons without requiring PIL.
Creates a 1024x1024 purple circle PNG using only Python stdlib.
Run this before `cargo tauri icon`.
"""
import os
import struct
import zlib

ICONS_DIR = os.path.join(os.path.dirname(__file__), "..", "desktop", "src-tauri", "icons")
os.makedirs(ICONS_DIR, exist_ok=True)

def png_chunk(name: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(name + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + name + data + struct.pack(">I", crc)

def make_png(width: int, height: int) -> bytes:
    """Create a purple circle on transparent background."""
    cx, cy = width // 2, height // 2
    r_outer = int(width * 0.46)
    r_inner = int(width * 0.18)

    raw_rows = bytearray()
    for y in range(height):
        raw_rows.append(0)  # filter: None
        for x in range(width):
            dx, dy = x - cx, y - cy
            dist2 = dx * dx + dy * dy
            if dist2 <= r_outer * r_outer:
                # Inside circle — purple #6C63FF with alpha
                alpha = 255
                if dist2 <= r_inner * r_inner:
                    # White dot in center (represents the "S" glyph)
                    raw_rows += bytes([255, 255, 255, alpha])
                else:
                    raw_rows += bytes([0x6C, 0x63, 0xFF, alpha])
            else:
                raw_rows += bytes([0, 0, 0, 0])  # transparent

    compressed = zlib.compress(bytes(raw_rows), 9)

    chunks = (
        b"\x89PNG\r\n\x1a\n"
        + png_chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
        + png_chunk(b"IDAT", compressed)
        + png_chunk(b"IEND", b"")
    )
    return chunks


# Generate the source icon (1024x1024)
source_path = os.path.join(ICONS_DIR, "source.png")
png_data = make_png(1024, 1024)
with open(source_path, "wb") as f:
    f.write(png_data)

# Also generate required sizes directly for dev builds
for size in [32, 128]:
    data = make_png(size, size)
    with open(os.path.join(ICONS_DIR, f"{size}x{size}.png"), "wb") as f:
        f.write(data)

data_256 = make_png(256, 256)
with open(os.path.join(ICONS_DIR, "128x128@2x.png"), "wb") as f:
    f.write(data_256)

print(f"✓ Base icons written to {ICONS_DIR}")
print()
print("Next step — generate all required formats (icns, ico, etc.):")
print("  cd desktop && cargo tauri icon src-tauri/icons/source.png")
