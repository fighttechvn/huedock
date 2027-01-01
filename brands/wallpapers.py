#!/usr/bin/env python3
"""Draws the wallpapers behind the pictures for the Store: flat hills in the colours of a skin. Needs Pillow.
   python3 brands/wallpapers.py <folder> [skin ...]      makes <skin>-light.png and <skin>-dark.png"""
import math
import re
import sys
from pathlib import Path

from PIL import Image, ImageDraw

W, H, SHARP = 1920, 1080, 2
source = (Path(__file__).parent.parent / "crates/shapes/src/skin.rs").read_text(encoding="utf-8")
SKINS = {i: [int(c, 16) for c in cs.split(", ")] for i, cs in re.findall(r'skin\("(\w+)", "[^"]+", \[((?:0x\w{6}(?:, )?){4})\]\)', source)}


def rgb(c):
    return (c >> 16, c >> 8 & 255, c & 255)


def mix(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def draw(skin, dark):
    accent, bright, light, night = map(rgb, SKINS[skin])
    sky, land, sun = (night, mix(night, bright, 0.5), bright) if dark else (light, mix(light, accent, 0.75), accent)
    img = Image.new("RGB", (W * SHARP, H * SHARP), mix(sky, land, 0.10))
    d = ImageDraw.Draw(img)
    x, y, r = 1340 * SHARP, 400 * SHARP, 170 * SHARP
    d.ellipse((x - r, y - r, x + r, y + r), fill=mix(sky, sun, 0.85))
    for n in range(4):
        base, high, wide = 560 + n * 120, 90 - n * 12, 620 + n * 170
        top = [(px * SHARP, (base + high * math.sin(px / wide * math.tau + n * 1.9) + high / 3 * math.sin(px / wide * 5 + n)) * SHARP) for px in range(0, W + 8, 8)]
        d.polygon([(0, H * SHARP), *top, (W * SHARP, H * SHARP)], fill=mix(sky, land, 0.30 + n * 0.2))
    return img.resize((W, H), Image.LANCZOS)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for skin in sys.argv[2:] or SKINS:
        for dark in (False, True):
            draw(skin, dark).quantize(64).save(out / f"{skin}-{'dark' if dark else 'light'}.png", optimize=True)
