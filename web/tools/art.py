#!/usr/bin/env python3
"""Draws the original scenery, props and enemy outfits into web/art. Needs Pillow and numpy.

Run it from the repository's web folder after changing anything here; the results are committed.
"""
import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

OUT = Path("art")
W, H = 512, 192


def save(image, name):
    colours = image.convert("RGBA").quantize(64, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)
    image = colours if name.startswith("bg_") else image
    image.save(OUT / f"{name}.png", optimize=True)


def gradient(stops, bands=26):
    """Vertical bands of colour, like a limited-palette sky."""
    image = Image.new("RGBA", (W, H))
    draw = ImageDraw.Draw(image)
    for y in range(H):
        t = int(y / H * bands) / (bands - 1)
        for (a, ca), (b, cb) in zip(stops, stops[1:]):
            if a <= t <= b or b == 1:
                if t <= b:
                    k = (t - a) / (b - a)
                    draw.line([(0, y), (W, y)], fill=tuple(int(p + (q - p) * k) for p, q in zip(ca, cb)) + (255,))
                    break
    return image


def ridge(seed, base, height, rough=4):
    """Heights that join up at both ends, so the layer can repeat."""
    rng = random.Random(seed)
    waves = [(n, rng.uniform(0, math.tau), rng.uniform(0.4, 1) / n**0.9) for n in range(1, rough * 6)]
    total = sum(w[2] for w in waves) * 0.45
    rises = [sum(a * math.sin(math.tau * n * x / W + p) for n, p, a in waves) / total for x in range(W)]
    # Valleys stay shallow, so nothing drops away like a cliff.
    return [base - height * (rise if rise > 0 else rise * 0.3) for rise in rises]


def mountains(image, seed, base, height, colour, snow=None, rough=4):
    draw = ImageDraw.Draw(image)
    tops = ridge(seed, base, height, rough)
    rng = random.Random(seed + 1)
    for x, y in enumerate(tops):
        draw.line([(x, int(y)), (x, H)], fill=colour)
        depth = (base - y) * 0.55 + rng.randint(-2, 2)
        if snow and depth > 1:
            draw.line([(x, int(y)), (x, int(y + depth))], fill=snow)
    return tops


def wrap(draw_at, x, reach=90):
    draw_at(x)
    if x < reach:
        draw_at(x + W)
    if x > W - reach:
        draw_at(x - W)


def mist(image, y, depth, colour, strength):
    layer = np.zeros((H, W, 4), np.uint8)
    layer[..., :3] = colour
    for row in range(H):
        k = max(0, 1 - abs(row - y) / depth)
        layer[row, :, 3] = int(int(k * 6) / 6 * strength)
    image.alpha_composite(Image.fromarray(layer))


def pagoda(draw, x, ground, tiers, size, colour, windows=None):
    y = ground
    for i in range(tiers):
        half = int(size * (1 - i / (tiers + 1.5)))
        tall = int(size * 0.62)
        draw.rectangle([x - half * 0.6, y - tall, x + half * 0.6, y], fill=colour)
        if windows:
            for wx in range(int(-half * 0.4), int(half * 0.4) + 1, 5):
                draw.rectangle([x + wx - 1, y - tall * 0.6, x + wx, y - tall * 0.25], fill=windows)
        y -= tall
        # Roofs sweep up at the corners.
        draw.polygon([(x - half - 4, y - 2), (x - half, y + 2), (x + half, y + 2), (x + half + 4, y - 2),
                      (x + half * 0.6, y - 4), (x + half * 0.3, y - size * 0.24), (x - half * 0.3, y - size * 0.24),
                      (x - half * 0.6, y - 4)], fill=colour)
        y -= int(size * 0.2)
    draw.line([(x, y), (x, y - size * 0.55)], fill=colour)


def pine(draw, x, ground, tall, colour):
    draw.rectangle([x, ground - tall * 0.3, x + 1, ground], fill=colour)
    for i in range(5):
        k = i / 5
        half = tall * 0.24 * (1 - k * 0.8)
        y = ground - tall * (0.15 + k * 0.7)
        draw.polygon([(x - half, y), (x + half + 1, y), (x + 1, y - tall * 0.27), (x, y - tall * 0.27)], fill=colour)


def bamboo(image, seed, count, colour, shade, leaf, width):
    draw = ImageDraw.Draw(image)
    rng = random.Random(seed)
    for _ in range(count):
        x0, lean = rng.randrange(W), rng.uniform(-10, 10)

        def stalk(x, lean=lean, state=rng.randrange(1 << 30)):
            local = random.Random(state)
            y = H
            while y > -20:
                joint = local.randint(20, 32)
                a, b = x + lean * (H - y) / H, x + lean * (H - y + joint) / H
                draw.line([(a, y), (b, y - joint + 1)], fill=colour, width=width)
                draw.line([(a + width / 2, y), (b + width / 2, y - joint + 1)], fill=shade)
                draw.line([(b - width / 2 - 1, y - joint), (b + width / 2, y - joint)], fill=shade)
                if y < H * 0.75 and local.random() < 0.7:
                    side = local.choice([-1, 1])
                    for k in range(local.randint(2, 4)):
                        lx, ly = b + side * k * 3, y - joint + k * 2
                        draw.polygon([(lx, ly), (lx + side * 10, ly + 5 + k), (lx + side * 4, ly + 4)], fill=leaf)
                y -= joint

        wrap(stalk, x0)


def empty():
    return Image.new("RGBA", (W, H), (0, 0, 0, 0))


def backgrounds():
    # Title: a red sun over misty water.
    sky = gradient([(0, (46, 20, 52)), (0.35, (120, 34, 62)), (0.65, (222, 84, 62)), (1, (250, 178, 98))])
    save(sky, "bg_title_0")
    layer = empty()
    mountains(layer, 11, 122, 34, (142, 44, 66, 255))
    mist(layer, 128, 26, (244, 140, 92), 130)
    save(layer, "bg_title_1")
    layer = empty()
    mountains(layer, 23, 150, 24, (82, 24, 54, 255))
    draw = ImageDraw.Draw(layer)
    wrap(lambda x: pagoda(draw, x, 140, 5, 17, (62, 18, 46, 255), (255, 190, 100, 255)), 392)
    for x in (30, 58, 74, 300, 322, 446, 470):
        pine(draw, x, 158, 30 + x % 17, (58, 18, 44, 255))
    mist(layer, 160, 22, (230, 110, 80), 110)
    save(layer, "bg_title_2")

    # Moonlit bamboo.
    sky = gradient([(0, (8, 12, 34)), (0.5, (18, 36, 70)), (1, (44, 84, 106))])
    draw = ImageDraw.Draw(sky)
    rng = random.Random(5)
    for _ in range(110):
        shine = rng.randint(90, 230)
        draw.point((rng.randrange(W), rng.randrange(H * 2 // 3)), fill=(shine, shine, min(255, shine + 25), 255))
    save(sky, "bg_night_0")
    layer = empty()
    mountains(layer, 31, 132, 28, (20, 44, 74, 255))
    draw = ImageDraw.Draw(layer)
    mist(layer, 146, 34, (96, 146, 160), 110)
    wrap(lambda x: pagoda(draw, x, 140, 4, 17, (9, 18, 40, 255), (250, 206, 120, 255)), 150)
    save(layer, "bg_night_1")
    layer = empty()
    bamboo(layer, 41, 26, (24, 62, 70, 255), (16, 44, 54, 255), (28, 74, 74, 255), 3)
    mist(layer, 176, 40, (70, 122, 130), 90)
    save(layer, "bg_night_2")
    layer = empty()
    bamboo(layer, 43, 12, (12, 34, 40, 255), (7, 22, 30, 255), (14, 42, 44, 255), 6)
    save(layer, "bg_night_3")

    # Frozen pass.
    save(gradient([(0, (92, 124, 168)), (0.5, (158, 188, 216)), (1, (228, 236, 244))]), "bg_snow_0")
    layer = empty()
    mountains(layer, 53, 118, 60, (122, 148, 184, 255), (236, 242, 250, 255), 5)
    mist(layer, 132, 34, (226, 234, 244), 170)
    save(layer, "bg_snow_1")
    layer = empty()
    mountains(layer, 59, 152, 34, (86, 110, 148, 255), (214, 226, 240, 255), 4)
    draw = ImageDraw.Draw(layer)
    wrap(lambda x: pagoda(draw, x, 144, 3, 16, (62, 74, 108, 255), (255, 214, 140, 255)), 236)
    mist(layer, 172, 30, (214, 226, 240), 150)
    save(layer, "bg_snow_2")
    layer = empty()
    draw = ImageDraw.Draw(layer)
    rng = random.Random(8)
    for x in sorted(rng.randrange(W) for _ in range(24)):
        tall = rng.randint(36, 74)
        wrap(lambda at: pine(draw, at, H, tall, (46, 66, 96, 255)), x)
        wrap(lambda at: pine(draw, at, H - tall // 3, tall * 0.6, (190, 206, 226, 255)), x)
        wrap(lambda at: pine(draw, at + 1, H - tall // 3 + 5, tall * 0.55, (58, 80, 112, 255)), x)
    save(layer, "bg_snow_3")

    # Burning castle.
    save(gradient([(0, (28, 8, 16)), (0.45, (98, 20, 20)), (0.8, (212, 78, 28)), (1, (250, 160, 60))]), "bg_castle_0")
    layer = empty()
    draw = ImageDraw.Draw(layer)
    rng = random.Random(77)
    for cx in (70, 250, 420):
        def smoke(x, state=rng.randrange(1 << 30)):
            local = random.Random(state)
            for i in range(26):
                r = 5 + i * 0.9
                sx = x + i * 2.2 + local.uniform(-4, 4)
                draw.ellipse([sx - r, 142 - i * 6 - r, sx + r, 142 - i * 6 + r], fill=(52, 16, 22, 255))
        wrap(smoke, cx)
    mountains(layer, 67, 150, 16, (74, 16, 22, 255))
    save(layer, "bg_castle_1")
    layer = empty()
    draw = ImageDraw.Draw(layer)
    dark, glow = (36, 10, 18, 255), (255, 170, 60, 255)
    draw.rectangle([0, 160, W, H], fill=dark)
    for x in range(0, W, 16):
        draw.rectangle([x, 153, x + 8, 160], fill=dark)
    for x, tiers, size in ((104, 5, 26), (170, 3, 18), (344, 6, 24), (442, 3, 20)):
        wrap(lambda at: pagoda(draw, at, 158, tiers, size, dark, glow), x)
    for x in range(0, W, 7):
        tall = 8 + 7 * math.sin(math.tau * 5 * x / W) + rng.randint(0, 6)
        for k, colour in ((1, (112, 30, 20, 255)), (0.6, (150, 52, 22, 255)), (0.3, (188, 84, 32, 255))):
            draw.polygon([(x - 4 * k, H), (x + 4 * k, H), (x + rng.randint(-2, 2), H - tall * k * 1.6)], fill=colour)
    save(layer, "bg_castle_2")


def recolour(name, change, target):
    image = np.array(Image.open(f"../images/{name}.png").convert("RGBA")).astype(float)
    rgb = image[..., :3]
    light = rgb.max(2)
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    parts = {
        "cloth": (b > r * 1.12) & (b >= g),
        "trim": (r > b * 1.5) & (g > b * 1.1) & (light > 90),
        "skin": (r > g * 1.6) & (r > b * 1.4) & (light > 60) & (g < 110),
    }
    out = rgb.copy()
    for part, mask in parts.items():
        colour, gain = change[part]
        shade = np.clip(light / (light[mask].max() if mask.any() else 1), 0, 1)[..., None] ** 0.8
        out = np.where(mask[..., None], np.array(colour) * shade * gain, out)
    image[..., :3] = np.clip(out, 0, 255)
    Image.fromarray(image.astype(np.uint8)).save(OUT / f"{target}_{name.lower()}.png", optimize=True)


def outfits():
    kits = {
        "ronin": {"cloth": ((206, 52, 58), 1), "trim": ((226, 214, 190), 1), "skin": ((230, 200, 170), 1)},
        "thrower": {"cloth": ((62, 158, 128), 1), "trim": ((70, 76, 92), 1), "skin": ((214, 224, 214), 1)},
        "shogun": {"cloth": ((104, 74, 150), 1), "trim": ((255, 206, 84), 1), "skin": ((255, 72, 72), 1.1)},
    }
    for target, kit in kits.items():
        for name in ("Idle", "Walk", "Run", "Jump", "Attack", "Hurt", "Dead", "Protection"):
            recolour(name, kit, target)


def prop(name, w, h, paint):
    image = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    paint(ImageDraw.Draw(image))
    image.save(OUT / f"{name}.png", optimize=True)


INK, RED, DEEP = (24, 14, 26, 255), (206, 44, 44, 255), (140, 24, 38, 255)
STONE, PALE, DIM = (112, 118, 136, 255), (164, 170, 186, 255), (70, 74, 94, 255)


def gate(d):
    for x in (18, 70):
        d.rectangle([x, 24, x + 8, 109], fill=RED)
        d.rectangle([x + 6, 24, x + 8, 109], fill=DEEP)
        d.rectangle([x - 2, 102, x + 10, 109], fill=INK)
    d.rectangle([10, 36, 86, 42], fill=RED)
    d.rectangle([10, 41, 86, 42], fill=DEEP)
    d.rectangle([44, 18, 52, 36], fill=RED)
    d.rectangle([43, 20, 53, 32], fill=(244, 214, 130, 255), outline=INK)
    d.polygon([(0, 6), (8, 12), (88, 12), (96, 6), (92, 20), (4, 20)], fill=RED)
    d.polygon([(0, 4), (8, 9), (88, 9), (96, 4), (96, 7), (88, 13), (8, 13), (0, 7)], fill=INK)


def lantern(d):
    d.rectangle([5, 42, 19, 46], fill=DIM)
    d.rectangle([9, 26, 15, 42], fill=STONE)
    d.rectangle([13, 26, 15, 42], fill=DIM)
    d.rectangle([4, 23, 20, 26], fill=PALE)
    d.rectangle([6, 13, 18, 23], fill=STONE)
    d.rectangle([9, 15, 15, 21], fill=(255, 206, 110, 255))
    d.rectangle([11, 17, 13, 20], fill=(255, 246, 206, 255))
    d.polygon([(1, 13), (23, 13), (17, 6), (7, 6)], fill=PALE)
    d.line([(1, 13), (23, 13)], fill=DIM)
    d.rectangle([10, 2, 14, 6], fill=STONE)


def shrine(lit):
    def paint(d):
        d.rectangle([3, 42, 29, 47], fill=DIM)
        d.rectangle([7, 38, 25, 42], fill=STONE)
        d.rectangle([9, 18, 23, 38], fill=RED if lit else (92, 70, 78, 255))
        d.rectangle([21, 18, 23, 38], fill=DEEP if lit else (64, 48, 58, 255))
        d.rectangle([12, 23, 20, 38], fill=(255, 220, 130, 255) if lit else INK)
        d.polygon([(1, 18), (31, 18), (26, 12), (20, 6), (12, 6), (6, 12)], fill=(58, 48, 66, 255))
        d.line([(1, 18), (31, 18)], fill=INK)
        d.rectangle([14, 2, 18, 6], fill=(244, 206, 100, 255) if lit else STONE)
    return paint


def scroll(d):
    d.rectangle([5, 4, 19, 20], fill=(250, 236, 200, 255))
    d.rectangle([17, 4, 19, 20], fill=(216, 194, 150, 255))
    for y in (2, 19):
        d.rectangle([3, y, 21, y + 3], fill=RED)
        d.rectangle([1, y + 1, 23, y + 2], fill=(244, 206, 100, 255))
    for y in (8, 11, 14):
        d.line([(8, y), (15 - y % 3, y)], fill=INK)


def star(d):
    d.polygon([(8, 0), (10, 6), (16, 8), (10, 10), (8, 16), (6, 10), (0, 8), (6, 6)], fill=(206, 216, 232, 255), outline=(66, 74, 98, 255))
    d.rectangle([7, 7, 9, 9], fill=(40, 44, 62, 255))


def spikes(d):
    for x in range(0, 32, 8):
        d.polygon([(x, 31), (x + 7, 31), (x + 4, 11 + x % 16 // 4)], fill=PALE)
        d.polygon([(x + 4, 31), (x + 7, 31), (x + 4, 11 + x % 16 // 4)], fill=STONE)
        d.point((x + 4, 11 + x % 16 // 4), fill=(236, 240, 250, 255))
    d.rectangle([0, 29, 31, 31], fill=DIM)


def plank(d):
    d.rectangle([0, 0, 31, 9], fill=(150, 100, 60, 255))
    d.rectangle([0, 0, 31, 2], fill=(196, 144, 88, 255))
    d.rectangle([0, 8, 31, 9], fill=(92, 56, 40, 255))
    for x in (7, 16, 26):
        d.line([(x, 1), (x - 2, 9)], fill=(92, 56, 40, 255))
    d.line([(0, 0), (0, 9)], fill=(92, 56, 40, 255))


def carriage(d):
    d.rounded_rectangle([0, 0, 95, 15], 4, fill=STONE)
    d.rectangle([2, 0, 93, 4], fill=PALE)
    d.rectangle([3, 12, 92, 15], fill=DIM)
    for x in (16, 48, 80):
        d.ellipse([x - 5, 5, x + 5, 14], fill=INK)
        d.ellipse([x - 3, 7, x + 3, 12], fill=(118, 230, 214, 255))


def cracked(d):
    """Only the cracks: the wall tile of the level shows through."""
    paths = ([(6, 0), (12, 9), (8, 16), (16, 22), (13, 31)], [(12, 9), (22, 7), (31, 12)], [(16, 22), (25, 20), (28, 31)])
    for shift, colour in ((1, (255, 255, 255, 90)), (0, (10, 4, 16, 255))):
        for path in paths:
            d.line([(x + shift, y + shift) for x, y in path], fill=colour, width=2)


def sign(d):
    d.rectangle([13, 16, 17, 39], fill=(92, 56, 40, 255))
    d.rectangle([1, 3, 29, 18], fill=(150, 100, 60, 255), outline=(70, 42, 32, 255))
    d.line([(2, 4), (28, 4)], fill=(196, 144, 88, 255))
    for y in (8, 11, 14):
        d.line([(6, y), (24 - y % 4 * 2, y)], fill=(70, 42, 32, 255))


def launcher(d):
    d.rectangle([0, 0, 31, 31], fill=DIM)
    d.ellipse([3, 3, 28, 28], fill=INK, outline=PALE)


def sun(d):
    for r, colour in ((31, (255, 96, 64, 255)), (28, (255, 122, 76, 255)), (23, (255, 150, 92, 255))):
        d.ellipse([32 - r, 32 - r, 32 + r, 32 + r], fill=colour)


def moon(d):
    d.ellipse([1, 1, 46, 46], fill=(226, 234, 246, 255))
    for x, y, r in ((16, 16, 6), (31, 27, 7), (18, 34, 4), (33, 12, 3)):
        d.ellipse([x - r, y - r, x + r, y + r], fill=(196, 208, 228, 255))


# Deep rock, cracks, mid stone, light stone, then dark and light growth on top.
THEMES = [
    [(56, 0, 44), (34, 42, 92), (86, 106, 137), (139, 171, 191), (21, 137, 104), (70, 198, 87)],
    [(38, 34, 70), (66, 64, 112), (122, 124, 164), (214, 212, 226), (60, 128, 96), (128, 196, 112)],
    [(12, 16, 38), (24, 40, 74), (48, 78, 110), (92, 138, 158), (18, 92, 88), (54, 164, 122)],
    [(38, 50, 84), (62, 82, 126), (112, 138, 180), (178, 202, 228), (222, 234, 246), (248, 252, 255)],
    [(34, 8, 18), (76, 22, 30), (118, 54, 50), (186, 110, 80), (150, 40, 24), (255, 138, 44)],
    [(30, 8, 30), (70, 24, 54), (124, 60, 86), (208, 142, 132), (156, 24, 44), (236, 64, 64)],
]


def tiles():
    """One row per level, one column per set of open sides: 1 top, 2 right, 4 bottom, 8 left."""
    deep = Image.open("../maps/Tile_12.png").convert("RGBA")
    top = Image.open("../maps/Tile_15.png").convert("RGBA")
    rock, grass = (56, 0, 44, 255), ((21, 137, 104, 255), (70, 198, 87, 255), (44, 91, 109, 255))
    face, bare = Image.new("RGBA", (32, 32)), Image.new("RGBA", (32, 32))
    for x in range(32):
        for y in range(32):
            colour = top.getpixel((x, y))
            if colour != rock:
                face.putpixel((x, y), colour)
                bare.putpixel((x, y), (139, 171, 191, 255) if colour in grass else colour)
    old = [(56, 0, 44), (34, 42, 92), (86, 106, 137), (139, 171, 191), (21, 137, 104), (70, 198, 87)]
    sheet = Image.new("RGBA", (16 * 32, len(THEMES) * 32))
    for row, theme in enumerate(THEMES):
        colours = dict(zip(old, theme)) | {(44, 91, 109): theme[4]}
        for sides in range(16):
            tile = deep.copy()
            for bit, turn in ((4, 180), (8, 90), (2, 270)):
                if sides & bit:
                    tile.alpha_composite(bare.rotate(turn))
            if sides & 1:
                tile.alpha_composite(face)
            tile.putdata([colours.get(p[:3], p[:3]) + (255,) for p in tile.getdata()])
            sheet.paste(tile, (sides * 32, row * 32))
    sheet.convert("RGB").save(OUT / "tiles.png", optimize=True)


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    backgrounds()
    outfits()
    tiles()
    for name, w, h, paint in [
        ("gate", 97, 110, gate), ("lantern", 24, 47, lantern), ("shrine", 32, 48, shrine(False)),
        ("shrine_lit", 32, 48, shrine(True)), ("scroll", 24, 24, scroll), ("star", 17, 17, star),
        ("spikes", 32, 32, spikes), ("plank", 32, 10, plank), ("carriage", 96, 16, carriage),
        ("cracked", 32, 32, cracked), ("sign", 31, 40, sign), ("launcher", 32, 32, launcher),
        ("sun", 64, 64, sun), ("moon", 48, 48, moon),
    ]:
        prop(name, w, h, paint)
