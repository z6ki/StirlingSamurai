#!/usr/bin/env python3
"""Draws every picture in the game into web/art. Nothing here comes from another work. Needs Pillow and numpy.

Run it from the repository's web folder after changing anything here; the results are committed.
"""
import math
import random
from pathlib import Path

import numpy as np
from figures import everyone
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


def lamp(d):
    """A stone bowl of oil on a post. The game adds the flame."""
    d.rectangle([5, 31, 18, 34], fill=DIM)
    d.rectangle([9, 11, 14, 31], fill=STONE)
    d.rectangle([13, 11, 14, 31], fill=DIM)
    d.polygon([(2, 4), (21, 4), (17, 11), (6, 11)], fill=STONE)
    d.line([(2, 4), (21, 4)], fill=PALE)
    d.rectangle([10, 1, 13, 4], fill=INK)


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


def fire():
    """Eight frames that join up into a loop."""
    strip = Image.new("RGBA", (32 * 8, 40))
    ys, xs = np.mgrid[0:40, 0:32]
    for i in range(8):
        a = math.tau * i / 8
        up = (39.5 - ys) / 38
        heat = np.zeros((40, 32))
        for k, (x0, tall, wide) in enumerate(((16, 1, 9), (8, 0.62, 6), (24.5, 0.68, 6))):
            tall = tall * (0.88 + 0.12 * math.sin(a + k * 2.1))
            sway = np.sin(up * 7 - a + k * 2) * up * 5
            half = wide * np.clip(1 - up / tall, 0, 1) ** 0.75 * (0.75 + 0.6 * np.clip(up / tall, 0, 0.4))
            heat = np.maximum(heat, np.clip(1 - np.abs(xs + 0.5 - x0 - sway) / np.maximum(half, 0.01), 0, 1) * (1.15 - up / tall * 0.5))
        frame = np.zeros((40, 32, 4), np.uint8)
        for level, colour in ((0.02, (150, 30, 24)), (0.2, (226, 74, 28)), (0.42, (255, 148, 40)), (0.66, (255, 222, 110)), (0.88, (255, 250, 214))):
            frame[heat > level] = (*colour, 255)
        strip.paste(Image.fromarray(frame), (i * 32, 0))
    strip.save(OUT / "fire.png", optimize=True)


def shaded(size, colour, bumps, seed):
    """A lumpy stone ball."""
    ys, xs = np.mgrid[0:size, 0:size] + 0.5 - size / 2
    angle, far = np.arctan2(ys, xs), np.hypot(xs, ys)
    rng = random.Random(seed)
    edge = size / 2 - 2 - sum(bumps / n * (1 + np.sin(angle * n + rng.uniform(0, 6))) for n in (3, 5, 8))
    tone = 0.62 - (xs * 0.5 + ys * 0.85) / size
    for _ in range(9):
        cx, cy, r = rng.uniform(-0.3, 0.3) * size, rng.uniform(-0.3, 0.3) * size, rng.uniform(2, 5)
        d = np.hypot(xs - cx, ys - cy)
        tone = np.where(d < r, tone - 0.16, np.where(d < r + 1, tone + 0.1, tone))
    tone = np.floor(np.clip(tone, 0.12, 1) * 6) / 6
    out = np.zeros((size, size, 4), np.uint8)
    out[..., :3] = np.clip(np.array(colour) * (0.45 + tone[..., None] * 0.75), 0, 255)
    out[..., 3] = (far <= edge) * 255
    out[(far <= edge) & (far > edge - 1.4), :3] = INK[:3]
    return Image.fromarray(out)


def coin(d):
    d.ellipse([1, 1, 22, 22], fill=(150, 88, 34, 255))
    d.ellipse([2, 2, 21, 20], fill=(246, 192, 70, 255))
    d.arc([3, 3, 20, 19], 160, 300, fill=(255, 238, 164, 255), width=2)
    d.ellipse([5, 5, 18, 17], outline=(196, 128, 46, 255))
    d.rectangle([9, 8, 14, 13], fill=(92, 50, 34, 255))
    d.line([(9, 14), (14, 14)], fill=(255, 238, 164, 255))
    for x, y in ((11, 6), (11, 16), (7, 11), (16, 11)):
        d.rectangle([x, y, x + 1, y], fill=(150, 88, 34, 255))


def heart(d):
    shape = ["..XXXX....XXXX..", ".XXXXXX..XXXXXX.", "XXXXXXXXXXXXXXXX", "XXXXXXXXXXXXXXXX", "XXXXXXXXXXXXXXXX", "XXXXXXXXXXXXXXXX",
             ".XXXXXXXXXXXXXX.", "..XXXXXXXXXXXX..", "...XXXXXXXXXX...", "....XXXXXXXX....", ".....XXXXXX.....", "......XXXX......", ".......XX......."]
    spots = {(x + 2, y + 3) for y, row in enumerate(shape) for x, c in enumerate(row) if c == "X"}
    for x, y in spots:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            d.point((x + dx, y + dy), fill=INK)
    for x, y in spots:
        d.point((x, y), fill=(170, 22, 46, 255) if x + y > 21 else (232, 48, 62, 255))
    d.rectangle([5, 5, 7, 6], fill=(255, 196, 196, 255))
    d.point((4, 7), fill=(255, 196, 196, 255))


def seal(d):
    """One tile of the light that bars the way: a chain of paper charms."""
    d.rectangle([14, 0, 17, 31], fill=(120, 20, 40, 255))
    for y in (0, 8, 16, 24):
        d.ellipse([12, y, 19, y + 7], outline=(255, 120, 96, 255))
    d.rectangle([9, 6, 22, 25], fill=(250, 236, 200, 255), outline=(140, 24, 38, 255))
    d.line([(15, 9), (15, 22)], fill=RED, width=2)
    d.line([(12, 12), (19, 12)], fill=RED)
    d.line([(11, 17), (20, 17)], fill=RED)
    d.line([(12, 21), (14, 19)], fill=RED)
    d.line([(17, 19), (19, 21)], fill=RED)


def icicle(d):
    for x0, x1, tip, colour in ((6, 26, 31, (92, 86, 122, 255)), (9, 22, 27, (140, 136, 172, 255)), (11, 15, 20, (206, 206, 228, 255))):
        d.polygon([(x0, 0), (x1, 0), ((x0 + x1) // 2 + 1, tip)], fill=colour)
    d.line([(6, 0), (16, 31)], fill=INK)
    d.line([(26, 0), (17, 31)], fill=INK)


def rod(d):
    """An iron pole that draws the lightning."""
    d.rectangle([14, 6, 17, 47], fill=DIM)
    d.line([(15, 6), (15, 47)], fill=PALE)
    d.polygon([(15, 0), (12, 9), (19, 9)], fill=(236, 240, 250, 255))
    d.rectangle([8, 13, 23, 15], fill=(200, 150, 70, 255))
    d.rectangle([9, 43, 22, 47], fill=INK)


# ------------------------------------------------------------------ ground

SIDE = 64


def stones(seed, count, gap=1.4):
    """Rounded stones that repeat every two tiles: which stone each pixel is in, and how near its edge."""
    rng = np.random.default_rng(seed)
    seeds = rng.uniform(0, SIDE, (count, 2))
    ys, xs = np.mgrid[0:SIDE, 0:SIDE] + 0.5
    far = []
    for x, y in seeds:
        dx, dy = np.abs(xs - x), np.abs(ys - y)
        far.append(np.hypot(np.minimum(dx, SIDE - dx), np.minimum(dy, SIDE - dy) * 1.25))
    far = np.array(far)
    order = np.sort(far, 0)
    return far.argmin(0), order[1] - order[0] - gap, seeds


def painted(dark, mid, light, tone, joint):
    """Four shades between two colours, with dark joints."""
    steps = np.array([np.array(dark) * 0.8 + np.array(mid) * 0.2, np.array(dark) * 0.35 + np.array(mid) * 0.65, mid, np.array(mid) * 0.45 + np.array(light) * 0.55])
    out = steps[np.clip((tone * 4).astype(int), 0, 3)]
    out[joint] = dark
    return out


def rubble(seed, count, dark, mid, light):
    which, edge, seeds = stones(seed, count)
    rng = np.random.default_rng(seed + 1)
    ys, xs = np.mgrid[0:SIDE, 0:SIDE] + 0.5
    dx = (xs - seeds[which, 0] + SIDE / 2) % SIDE - SIDE / 2
    dy = (ys - seeds[which, 1] + SIDE / 2) % SIDE - SIDE / 2
    tone = 0.42 + rng.uniform(-0.14, 0.14, count)[which] - (dx * 0.5 + dy) * 0.032
    return painted(dark, mid, light, tone, edge < 0)


def bricks(seed, wide, tall, dark, mid, light):
    rng = np.random.default_rng(seed)
    ys, xs = np.mgrid[0:SIDE, 0:SIDE]
    row = ys // tall
    along = (xs + (row % 2) * (wide // 2)) % SIDE
    col = along // wide
    x, y = along % wide, ys % tall
    tone = 0.45 + rng.uniform(-0.15, 0.15, (64, 64))[row, col] + (y < 2) * 0.28 - (y > tall - 4) * 0.2 - (x > wide - 4) * 0.1
    tone += (rng.random((SIDE, SIDE)) > 0.94) * -0.2
    return painted(dark, mid, light, tone, (x == wide - 1) | (y == tall - 1))


def planks(seed, dark, mid, light):
    rng = np.random.default_rng(seed)
    ys, xs = np.mgrid[0:SIDE, 0:SIDE]
    row, y = ys // 16, ys % 16
    grain = np.sin(math.tau * xs / SIDE * 2 + y * 0.9 + row * 2.4) + np.sin(math.tau * xs / SIDE * 5 + row)
    tone = 0.45 + rng.uniform(-0.12, 0.12, 4)[row] + grain * 0.09 + (y < 2) * 0.2
    joint = (y == 15) | (xs == (row * 23 + 9) % SIDE)
    out = painted(dark, mid, light, tone, joint)
    for r in range(4):
        at = (r * 23 + 9) % SIDE
        for dx in (-4, 4):
            out[r * 16 + 7, (at + dx) % SIDE] = dark
    return out


def kawara(dark, mid, light):
    """Overlapping roof tiles."""
    ys, xs = np.mgrid[0:SIDE, 0:SIDE]
    row = ys // 8
    x, y = (xs + (row % 2) * 8) % 16 + 0.5 - 8, ys % 8 + 0.5
    edge = 7.6 - (x / 8) ** 2 * 5
    lower = y > edge
    tone = np.where(lower, 0.2, 0.42 + y * 0.055 - np.abs(x + 2.5) * 0.045)
    return painted(dark, mid, light, tone, np.abs(y - edge) < 0.6)


def growth(style, x):
    """How far the top covering hangs down at a column."""
    if style == "grass":
        return 6 + [0, 3, 1, 4, 1, 2, 5, 1][(x * 5 + x // 3) % 8]
    if style == "snow":
        return int(7 + 2.6 * math.sin(math.tau * x / 32) + 1.4 * math.sin(math.tau * x / 32 * 3))
    return 4


# Filling, dark and light rock colours, then what lies on top and its colours.
THEMES = [
    (lambda c: rubble(3, 26, *c), ((34, 20, 38), (92, 66, 70), (160, 118, 98)), "grass", ((58, 74, 40), (126, 142, 58), (196, 186, 86))),
    (lambda c: bricks(5, 32, 16, *c), ((58, 52, 84), (138, 136, 164), (220, 216, 224)), "grass", ((44, 98, 84), (92, 160, 104), (166, 212, 130))),
    (lambda c: rubble(7, 22, *c), ((12, 16, 36), (44, 66, 92), (92, 134, 150)), "grass", ((14, 70, 74), (44, 136, 112), (112, 206, 150))),
    (lambda c: rubble(9, 18, *c), ((38, 48, 82), (100, 122, 164), (176, 198, 224)), "snow", ((176, 196, 224), (232, 240, 250), (255, 255, 255))),
    (lambda c: rubble(12, 15, *c), ((16, 12, 28), (58, 48, 80), (112, 98, 142)), "ledge", ((70, 62, 100), (132, 120, 168), (180, 170, 210))),
    (lambda c: planks(13, *c), ((26, 20, 28), (92, 68, 58), (146, 114, 88)), "ledge", ((66, 52, 54), (128, 102, 84), (190, 178, 164))),
    (lambda c: bricks(15, 32, 16, *c), ((30, 10, 18), (106, 56, 52), (176, 112, 84)), "ledge", ((116, 34, 26), (214, 92, 38), (255, 178, 80))),
    (lambda c: kawara(*c), ((14, 14, 32), (56, 62, 98), (120, 132, 176)), "ridge", ((36, 40, 70), (92, 100, 144), (176, 188, 222))),
    (lambda c: bricks(19, 16, 16, *c), ((30, 8, 28), (112, 44, 66), (196, 112, 112)), "ridge", ((132, 72, 34), (226, 168, 66), (255, 232, 150))),
]


def tiles():
    """Four rows per level, for even and odd columns and rows; one column per set of open sides:
    1 top, 2 right, 4 bottom, 8 left."""
    sheet = np.zeros((len(THEMES) * 4 * 32, 16 * 32, 3), np.uint8)
    for number, (fill, colours, style, cover) in enumerate(THEMES):
        rock = fill(colours)
        dark, _, light = (np.array(c, float) for c in colours)
        for part in range(4):
            px, py = part % 2 * 32, part // 2 * 32
            for sides in range(16):
                tile = rock[py:py + 32, px:px + 32].copy()
                for bit, turn in ((4, 2), (8, 1), (2, 3)):
                    if sides & bit:
                        # Turned so that the open side is on top.
                        face = np.rot90(tile, {2: 2, 1: 3, 3: 1}[turn])
                        face[0] = dark * 0.6
                        face[1:3] = face[1:3] * 0.6 + light * (0.4 if bit != 4 else 0.12)
                if sides & 1:
                    for x in range(32):
                        deep = growth(style, x)
                        low, mid, high = cover
                        tile[deep:deep + 2, x] = tile[deep:deep + 2, x] * 0.5
                        tile[:deep, x] = mid
                        tile[deep - 1, x] = low
                        tile[:2, x] = high
                        if style == "ridge" and x % 8 == 7:
                            tile[:deep, x] = low
                        if style == "ledge" and (x * 7 + px) % 13 == 0:
                            tile[1:deep, x] = low
                sheet[(number * 4 + part) * 32:(number * 4 + part + 1) * 32, sides * 32:sides * 32 + 32] = np.clip(tile, 0, 255)
    Image.fromarray(sheet).save(OUT / "tiles.png", optimize=True)


# ------------------------------------------------------------------ more scenery

def cloud(draw, x, y, size, colour, rng):
    for _ in range(9):
        dx, r = rng.uniform(-1, 1) * size, rng.uniform(0.25, 0.5) * size
        lift = (1 - abs(dx) / size) * size * 0.35
        draw.ellipse([x + dx - r, y - lift - r * 0.8, x + dx + r, y - lift + r * 0.8], fill=colour)
    draw.rectangle([x - size * 1.2, y, x + size * 1.2, y + size * 0.6], fill=(0, 0, 0, 0))


def clouds(seed, count, y, spread, size, shades):
    """Flat-bottomed clouds, each shade a little lower than the last."""
    layer = empty()
    rng = random.Random(seed)
    spots = [(rng.randrange(W), y + rng.uniform(-1, 1) * spread, size * rng.uniform(0.6, 1.2), rng.randrange(1 << 30)) for _ in range(count)]
    for x, cy, s, state in sorted(spots, key=lambda p: p[1]):
        one = empty()
        draw = ImageDraw.Draw(one)
        for k, colour in enumerate(shades):
            wrap(lambda at: cloud(draw, at + k * s * 0.12, cy + k * s * 0.16, s * (1 - k * 0.12), colour, random.Random(state)), x, 120)
        layer.alpha_composite(one)
    return layer


def trunk(draw, x, wide, colour, shade, rng):
    lean = rng.uniform(-12, 12)
    draw.polygon([(x - wide, H), (x - wide * 0.6 + lean, 0), (x + wide * 0.6 + lean, 0), (x + wide, H)], fill=colour)
    draw.polygon([(x + wide * 0.3, H), (x + wide * 0.2 + lean, 0), (x + wide * 0.6 + lean, 0), (x + wide, H)], fill=shade)
    draw.polygon([(x - wide * 2, H), (x - wide * 0.8, H - 16), (x + wide * 0.8, H - 16), (x + wide * 2, H)], fill=colour)
    for _ in range(3):
        y, side = rng.uniform(16, 90), rng.choice((-1, 1))
        at = x + lean * (1 - y / H)
        draw.line([(at, y), (at + side * 26, y - 16), (at + side * 40, y - 18)], fill=colour, width=max(2, int(wide * 0.4)))


def canopy(draw, seed, y, size, colours):
    rng = random.Random(seed)
    for colour, lift in colours:
        for x in range(0, W, 11):
            r = size * rng.uniform(0.6, 1.2)
            wrap(lambda at: draw.ellipse([at - r, y - lift - r, at + r, y - lift + r], fill=colour), x)


def roofs(draw, seed, y, wide, tall, colour, edge, window):
    rng = random.Random(seed)
    x = 0
    while x < W:
        w, h = rng.randint(*wide), rng.randint(*tall)
        w = min(w, W - x) if W - x - w > 20 else W - x
        top = y - h
        draw.rectangle([x + 6, top, x + w - 6, H], fill=colour)
        draw.polygon([(x - 3, top + 3), (x + 9, top - 12), (x + w - 9, top - 12), (x + w + 3, top + 3), (x + w, top + 6), (x, top + 6)], fill=colour)
        draw.line([(x + 9, top - 12), (x + w - 9, top - 12)], fill=edge)
        if window and rng.random() < 0.7:
            wx = x + rng.randint(12, max(13, w - 20))
            draw.rectangle([wx, top + 12, wx + 6, top + 19], fill=window)
            draw.line([(wx + 3, top + 12), (wx + 3, top + 19)], fill=colour)
        x += w


def more_backgrounds():
    # Dusk forest: warm light behind old trees.
    save(gradient([(0, (52, 34, 82)), (0.4, (138, 62, 98)), (0.7, (232, 122, 88)), (1, (255, 202, 126))]), "bg_forest_0")
    layer = empty()
    mountains(layer, 101, 128, 36, (150, 72, 98, 255))
    mountains(layer, 103, 146, 20, (112, 50, 84, 255))
    draw = ImageDraw.Draw(layer)
    for x in range(4, W, 17):
        pine(draw, x, 172, 26 + x * 7 % 23, (90, 40, 74, 255))
    draw.rectangle([0, 170, W, H], fill=(90, 40, 74, 255))
    mist(layer, 168, 26, (250, 158, 106), 120)
    save(layer, "bg_forest_1")
    layer = empty()
    draw = ImageDraw.Draw(layer)
    rng = random.Random(107)
    for i, x in enumerate((26, 118, 190, 288, 372, 470)):
        state = rng.randrange(1 << 30)
        wrap(lambda at: trunk(draw, at, 7 + i * 3 % 5, (64, 30, 62, 255), (48, 22, 52, 255), random.Random(state)), x)
    canopy(draw, 109, 6, 17, [((58, 28, 60, 255), -8), ((92, 40, 62, 255), 0), ((150, 66, 56, 255), 8)])
    mist(layer, 186, 26, (190, 90, 86), 110)
    save(layer, "bg_forest_2")
    layer = empty()
    draw = ImageDraw.Draw(layer)
    for i, x in enumerate((70, 330)):
        wrap(lambda at: trunk(draw, at, 15, (30, 14, 38, 255), (22, 10, 30, 255), random.Random(200 + i)), x)
    canopy(draw, 113, -10, 24, [((26, 12, 34, 255), -6), ((44, 20, 42, 255), 6)])
    rng = random.Random(115)
    for x in range(0, W, 5):
        draw.polygon([(x - 3, H), (x + 3, H), (x + rng.randint(-5, 5), H - rng.randint(6, 18))], fill=(26, 12, 34, 255))
    save(layer, "bg_forest_3")

    # Cloud temple: a high, bright morning.
    save(gradient([(0, (84, 140, 210)), (0.55, (160, 206, 236)), (1, (252, 232, 214))]), "bg_temple_0")
    white = ((196, 204, 232, 255), (228, 232, 246, 255), (255, 252, 250, 255))
    save(clouds(121, 9, 96, 46, 34, white), "bg_temple_1")
    layer = empty()
    draw = ImageDraw.Draw(layer)
    for x, tall, wide in ((78, 106, 34), (246, 76, 46), (420, 118, 30)):
        top = H - tall
        draw.polygon([(x - wide, H), (x - wide * 0.7, top + 14), (x - wide * 0.4, top), (x + wide * 0.45, top), (x + wide * 0.8, top + 20), (x + wide, H)], fill=(126, 142, 186, 255))
        draw.polygon([(x + wide * 0.1, top), (x + wide * 0.45, top), (x + wide * 0.8, top + 20), (x + wide, H), (x + wide * 0.4, H)], fill=(104, 118, 166, 255))
        draw.rectangle([x - wide * 0.4, top - 2, x + wide * 0.45, top + 2], fill=(116, 164, 150, 255))
        pagoda(draw, x, top, 4 if tall > 90 else 3, 17, (96, 74, 118, 255), (255, 226, 160, 255))
        pine(draw, x + wide * 0.38, top, 18, (74, 112, 120, 255))
    layer.alpha_composite(clouds(123, 8, 178, 10, 34, white))
    save(layer, "bg_temple_2")
    layer = clouds(127, 7, 196, 6, 46, ((176, 188, 224, 235), (214, 220, 242, 235), (246, 244, 250, 235)))
    save(layer, "bg_temple_3")

    # Echoing caves: columns of stone and glowing crystals.
    save(gradient([(0, (8, 6, 20)), (0.5, (24, 20, 50)), (1, (44, 38, 82))]), "bg_cave_0")
    for name, seed, colour, crystal, size in (("bg_cave_1", 131, (30, 26, 60, 255), (70, 120, 170, 255), 0.8), ("bg_cave_2", 137, (18, 14, 38, 255), (96, 216, 220, 255), 1.2)):
        layer = empty()
        draw = ImageDraw.Draw(layer)
        rng = random.Random(seed)
        for x in range(0, W, 14):
            up, down = rng.uniform(8, 62) * size, rng.uniform(6, 46) * size
            wide = rng.uniform(8, 16)
            wrap(lambda at: draw.polygon([(at - wide, -1), (at + wide, -1), (at + 1, up)], fill=colour), x)
            wrap(lambda at: draw.polygon([(at - wide, H), (at + wide, H), (at - 1, H - down)], fill=colour), x)
        for x in (90, 300, 440) if size < 1 else (180, 390):
            wide = 13 * size
            wrap(lambda at: draw.polygon([(at - wide * 2, 0), (at + wide * 2, 0), (at + wide * 0.7, H * 0.45), (at + wide * 1.8, H), (at - wide * 1.8, H), (at - wide * 0.7, H * 0.45)], fill=colour), x)
        for _ in range(9):
            x, tall = rng.randrange(W), rng.uniform(8, 18) * size
            y = H - rng.uniform(4, 26)
            for turn in (-0.5, 0, 0.45):
                tip = (x + math.sin(turn) * tall, y - math.cos(turn) * tall)
                wrap(lambda at: draw.polygon([(at - 3, y), (at + 3, y), (at + tip[0] - x, tip[1])], fill=crystal), x)
                wrap(lambda at: draw.line([(at, y), (at + tip[0] - x, tip[1])], fill=(210, 250, 250, 255)), x)
        save(layer, name)

    # Rainy harbour: masts and lamps against grey water.
    save(gradient([(0, (34, 46, 66)), (0.55, (74, 98, 116)), (1, (134, 156, 160))]), "bg_harbour_0")
    layer = clouds(141, 10, 40, 26, 44, ((44, 56, 76, 255), (56, 70, 92, 255), (72, 88, 108, 255)))
    draw = ImageDraw.Draw(layer)
    mountains(layer, 143, 126, 18, (64, 84, 104, 255))
    draw.rectangle([0, 128, W, H], fill=(62, 86, 104, 255))
    rng = random.Random(145)
    for _ in range(90):
        x, y = rng.randrange(W), rng.randrange(130, H)
        draw.line([(x, y), (x + rng.randint(6, 26), y)], fill=(92, 118, 134, 255) if rng.random() < 0.6 else (48, 70, 90, 255))
    save(layer, "bg_harbour_1")
    layer = empty()
    draw = ImageDraw.Draw(layer)
    dark, sail = (30, 38, 56, 255), (128, 92, 92, 255)

    def ship(x, k, y=158):
        draw.polygon([(x - 46 * k, y - 14 * k), (x - 34 * k, y + 6 * k), (x + 34 * k, y + 6 * k), (x + 52 * k, y - 20 * k), (x + 36 * k, y - 8 * k), (x - 30 * k, y - 6 * k)], fill=dark)
        draw.line([(x, y - 6), (x, y - 92 * k)], fill=dark, width=2)
        draw.polygon([(x - 26 * k, y - 82 * k), (x + 24 * k, y - 86 * k), (x + 28 * k, y - 28 * k), (x - 24 * k, y - 24 * k)], fill=sail)
        for i in range(1, 5):
            draw.line([(x - 25 * k, y - (82 - i * 12) * k), (x + 26 * k, y - (86 - i * 12) * k)], fill=(96, 66, 76, 255))
        draw.rectangle([x + 40 * k, y - 26 * k, x + 45 * k, y - 20 * k], fill=(255, 206, 110, 255))

    for x, k in ((96, 1.0), (268, 0.72), (424, 1.12)):
        wrap(lambda at: ship(at, k), x)
    roofs(draw, 149, H + 4, (46, 84), (14, 26), (22, 28, 44, 255), (52, 62, 84, 255), (255, 206, 110, 255))
    mist(layer, 164, 24, (134, 156, 160), 70)
    save(layer, "bg_harbour_2")

    # Thunder roofs: a town under the storm.
    save(gradient([(0, (14, 12, 34)), (0.55, (44, 38, 82)), (1, (98, 78, 128))]), "bg_storm_0")
    save(clouds(151, 14, 52, 36, 46, ((26, 24, 52, 255), (36, 34, 70, 255), (50, 46, 90, 255))), "bg_storm_1")
    layer = empty()
    draw = ImageDraw.Draw(layer)
    for x, tiers, size in ((70, 5, 22), (230, 6, 26), (404, 4, 20)):
        wrap(lambda at: pagoda(draw, at, 176, tiers, size, (36, 30, 66, 255), (250, 206, 120, 255)), x)
    roofs(draw, 153, 176, (40, 80), (6, 24), (30, 26, 58, 255), (62, 56, 104, 255), (250, 206, 120, 255))
    save(layer, "bg_storm_2")
    layer = empty()
    draw = ImageDraw.Draw(layer)
    roofs(draw, 157, H + 2, (70, 130), (12, 40), (16, 14, 36, 255), (52, 50, 92, 255), None)
    save(layer, "bg_storm_3")


def icon():
    """The picture on a phone's Home Screen: the samurai in front of the title's sun."""
    size = 60
    image = Image.open(OUT / "bg_title_0.png").convert("RGBA").crop((0, 20, 192, 192)).resize((size, size))
    disc = Image.open(OUT / "sun.png").convert("RGBA")
    image.alpha_composite(disc.resize((46, 46), Image.Resampling.NEAREST), (7, 5))
    sheet = Image.open(OUT / "samurai.png").convert("RGBA")
    figure = sheet.crop((0, 0, 128, sheet.height // 14))
    left, top, right, bottom = figure.getbbox()
    figure = figure.crop((left, top, right, bottom))
    image.alpha_composite(figure, (max(0, (size - figure.width) // 2), size - figure.height - 2))
    image.convert("RGB").resize((180, 180), Image.Resampling.NEAREST).save(Path("static/icon.png"), optimize=True)


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    backgrounds()
    more_backgrounds()
    tiles()
    fire()
    shaded(48, (140, 134, 160), 2.4, 4).save(OUT / "rock.png", optimize=True)
    for name, sheet in everyone():
        sheet.save(OUT / f"{name}.png", optimize=True)
    for name, w, h, paint in [
        ("gate", 97, 110, gate), ("lantern", 24, 47, lantern), ("lamp", 24, 36, lamp), ("shrine", 32, 48, shrine(False)),
        ("shrine_lit", 32, 48, shrine(True)), ("scroll", 24, 24, scroll), ("star", 17, 17, star),
        ("spikes", 32, 32, spikes), ("plank", 32, 10, plank), ("carriage", 96, 16, carriage),
        ("cracked", 32, 32, cracked), ("sign", 31, 40, sign), ("launcher", 32, 32, launcher),
        ("sun", 64, 64, sun), ("moon", 48, 48, moon), ("coin", 24, 24, coin), ("heart", 20, 20, heart),
        ("seal", 32, 32, seal), ("stalactite", 32, 32, icicle), ("rod", 32, 48, rod),
    ]:
        prop(name, w, h, paint)
    icon()
