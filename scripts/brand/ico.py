"""Packs PNG files into one .ico (PNG-compressed entries, supported since Windows Vista).

Usage: python3 scripts/brand/ico.py OUT.ico IN-16.png IN-32.png ...
"""
import struct, sys

out, *inputs = sys.argv[1:]
images = [open(p, "rb").read() for p in inputs]
header = struct.pack("<HHH", 0, 1, len(images))
offset = 6 + 16 * len(images)
entries, data = b"", b""
for png in images:
    assert png[:8] == b"\x89PNG\r\n\x1a\n", "not a PNG"
    width, height = struct.unpack(">II", png[16:24])
    entries += struct.pack("<BBBBHHII", width % 256, height % 256, 0, 0, 1, 32, len(png), offset + len(data))
    data += png
open(out, "wb").write(header + entries + data)
print("wrote", out)
