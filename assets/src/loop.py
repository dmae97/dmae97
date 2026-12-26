"""Lay rendered dial frames over the header and write an animated WebP.

Needs Pillow. The background is hero.html captured at 1280x560 without a dial.

python3 assets/src/loop.py <background.png> <frames-dir> <out.webp>
"""
import math
import sys
from pathlib import Path

from PIL import Image

SIZE, LEFT, TOP = 520, 1280 - 24 - 520, 24
FRAME_MS = 90

background, frames_dir, out = sys.argv[1:]
base = Image.open(background).convert("RGB")
assert base.size == (1280, 560), base.size


def fade(x, y):
    """Same ellipse as the mask in hero.html."""
    d = math.hypot((x / SIZE - 0.5) / 0.50, (y / SIZE - 0.54) / 0.42)
    return round(255 * min(1, max(0, (1 - d) / 0.14)))


mask = Image.new("L", (SIZE, SIZE))
mask.putdata([fade(x + 0.5, y + 0.5) for y in range(SIZE) for x in range(SIZE)])

frames = []
for path in sorted(Path(frames_dir).glob("*.png")):
    dial = Image.open(path).convert("RGBA").resize((SIZE, SIZE), Image.LANCZOS)
    alpha = Image.composite(dial.getchannel("A"), Image.new("L", dial.size), mask)
    frame = base.copy()
    frame.paste(dial.convert("RGB"), (LEFT, TOP), alpha)
    frames.append(frame)

frames[0].save(out, save_all=True, append_images=frames[1:], duration=FRAME_MS, loop=0, quality=82, method=6)
print(out, len(frames), "frames", Path(out).stat().st_size, "bytes")
