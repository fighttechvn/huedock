"""Draws the flat icon of a brand and everything Windows and the Store want of it: python brands/icons.py [Brand ...]

Colours come from icon.txt of the brand: ground, glass, then the three tiles and the mark of the open one. Needs Pillow.
"""
import sys
from pathlib import Path
from PIL import Image, ImageDraw

HERE = Path(__file__).parent
BIG = 2048


def draw(ground, glass, tiles, small=False):
    im = Image.new("RGBA", (BIG, BIG), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    at = lambda *v: [round(x * BIG) for x in v]
    d.rounded_rectangle(at(0.04, 0.04, 0.96, 0.96), round(0.21 * BIG), fill=ground)
    # The dock, and the tile under the pointer jumping out of it. Below 32 pixels both are coarser.
    top, side, high, gap = (0.50, 0.21, 0.32, 0.0) if small else (0.515, 0.17, 0.30, 0.035)
    d.rounded_rectangle(at(0.12, top, 0.88, 0.80), round((0.07 if small else 0.10) * BIG), fill=glass)
    middle = (top + 0.80) / 2
    for x, c in ((0.155 + gap, tiles[0]), (0.845 - gap - side, tiles[2])):
        d.rounded_rectangle(at(x, middle - side / 2, x + side, middle + side / 2), round(side * 0.28 * BIG), fill=c)
    low = top + 0.07
    d.rounded_rectangle(at(0.5 - high / 2, low - high, 0.5 + high / 2, low), round(high * 0.28 * BIG), fill=tiles[1])
    if not small:
        d.rounded_rectangle(at(0.44, 0.69, 0.56, 0.725), round(0.0175 * BIG), fill=tiles[3])
    return im


def make(brand):
    folder = HERE / brand
    ground, glass, *tiles = (folder / "icon.txt").read_text().split()
    full, low = draw(ground, glass, tiles), draw(ground, glass, tiles, True)
    at = lambda n: (low if n <= 24 else full).resize((n, n), Image.LANCZOS)
    for d in ("Assets", "Package", "store"):
        (folder / d).mkdir(exist_ok=True)
    sizes = (16, 20, 24, 32, 40, 48, 64, 128, 256)
    at(256).save(folder / "Assets/app.ico", sizes=[(n, n) for n in sizes], append_images=[at(n) for n in sizes[:-1]])
    at(512).save(folder / "Assets/icon.png")

    def on(w, h, n):
        im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        im.alpha_composite(at(n), ((w - n) // 2, (h - n) // 2))
        return im

    for scale in (100, 200):
        k = lambda v: v * scale // 100
        end = "" if scale == 100 else ".scale-200"
        on(k(150), k(150), k(100)).save(folder / f"Package/Square150x150Logo{end}.png")
        on(k(310), k(150), k(100)).save(folder / f"Package/Wide310x150Logo{end}.png")
        at(k(44)).save(folder / f"Package/Square44x44Logo{end}.png")
        at(k(50)).save(folder / f"Package/StoreLogo{end}.png")
    for n in (16, 24, 32, 48, 256):
        for plate in ("", "_altform-unplated", "_altform-lightunplated"):
            at(n).save(folder / f"Package/Square44x44Logo.targetsize-{n}{plate}.png")
    at(300).save(folder / "store/logo-300.png")


for name in sys.argv[1:] or [p.parent.name for p in HERE.glob("*/icon.txt")]:
    make(name)
    print(name)
