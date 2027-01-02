"""Every person, beast and bird in the game, posed as jointed puppets and drawn as pixel art.

Distances are pixels with x forward and y up from the ground between the feet. Angles are degrees,
0 pointing forward and 90 up. Each figure becomes one picture: a row per pose, a column per frame.
"""
import math

import numpy as np
from PIL import Image

INK = (20, 14, 28)
LIGHT = np.array((-0.45, 0.89))

# Frames of each pose, in the order of the rows. `Pose` in src/app/assets.rs lists the same.
FRAMES = {
    "idle": 6, "walk": 8, "run": 8, "jump": 6, "cut": 5, "rise": 5, "heavy": 6, "throw": 3,
    "hurt": 2, "dead": 6, "guard": 2, "dash": 1, "slide": 1, "thrust": 5,
}


class Canvas:
    def __init__(self, w, h, ground, scale=1.0, stands=True):
        self.w, self.h, self.k, self.stands = w, h, scale, stands
        ys, xs = np.mgrid[0:h, 0:w]
        # Pixel centres in figure space.
        self.x, self.y = xs + 0.5 - w / 2, ground - (ys + 0.5)
        self.rgb = np.zeros((h, w, 3), np.uint8)
        self.on = np.zeros((h, w), bool)

    def paint(self, inside, near, tone, ramp):
        """`near` is the inside grown by a pixel: it draws the dark line against what is behind."""
        edge = near & ~inside & self.on
        self.rgb[edge] = ramp[0]
        index = np.clip((tone * len(ramp[1:])).astype(int), 0, len(ramp) - 2)
        self.rgb[inside] = np.array(ramp[1:], np.uint8)[index][inside]
        self.on |= inside

    def limb(self, a, b, ra, rb, ramp):
        """A rounded, tapering bar."""
        k = self.k
        (ax, ay), (bx, by) = np.multiply(a, k), np.multiply(b, k)
        ra, rb = ra * k, rb * k
        dx, dy = bx - ax, by - ay
        length = max(dx * dx + dy * dy, 1e-6)
        t = np.clip(((self.x - ax) * dx + (self.y - ay) * dy) / length, 0, 1)
        ox, oy = self.x - ax - t * dx, self.y - ay - t * dy
        far, r = np.hypot(ox, oy), ra + (rb - ra) * t
        tone = 0.5 + 0.55 * (ox * LIGHT[0] + oy * LIGHT[1]) / np.maximum(r, 0.5)
        self.paint(far <= r, far <= r + 1, tone, ramp)

    def ball(self, at, r, ramp):
        self.limb(at, at, r, r, ramp)

    def plate(self, points, ramp, tilt=0.0):
        """A flat shape, lit from the top left."""
        pts = np.multiply(points, self.k)
        inside = np.zeros_like(self.on)
        near = np.full(self.x.shape, 1e9)
        n = len(pts)
        for i in range(n):
            (x1, y1), (x2, y2) = pts[i], pts[(i + 1) % n]
            crosses = (y1 > self.y) != (y2 > self.y)
            with np.errstate(divide="ignore", invalid="ignore"):
                inside ^= crosses & (self.x < (x2 - x1) * (self.y - y1) / (y2 - y1) + x1)
            dx, dy = x2 - x1, y2 - y1
            t = np.clip(((self.x - x1) * dx + (self.y - y1) * dy) / max(dx * dx + dy * dy, 1e-6), 0, 1)
            near = np.minimum(near, np.hypot(self.x - x1 - t * dx, self.y - y1 - t * dy))
        low, high = pts.min(0), pts.max(0)
        across = (self.x - low[0]) / max(high[0] - low[0], 1)
        up = (self.y - low[1]) / max(high[1] - low[1], 1)
        tone = 0.25 + 0.6 * up - 0.35 * across + tilt
        self.paint(inside, inside | (near <= 1), tone, ramp)

    def line(self, a, b, colour, wide=1.0):
        (ax, ay), (bx, by) = np.multiply(a, self.k), np.multiply(b, self.k)
        dx, dy = bx - ax, by - ay
        t = np.clip(((self.x - ax) * dx + (self.y - ay) * dy) / max(dx * dx + dy * dy, 1e-6), 0, 1)
        far = np.hypot(self.x - ax - t * dx, self.y - ay - t * dy)
        inside = far <= wide * max(self.k, 1) / 2 + 0.12
        self.rgb[inside] = colour
        self.on |= inside

    def finish(self):
        """Adds the dark outline."""
        on = self.on
        if self.stands:
            on &= self.y > -1
        grown = on.copy()
        grown[1:] |= on[:-1]
        grown[:-1] |= on[1:]
        grown[:, 1:] |= on[:, :-1]
        grown[:, :-1] |= on[:, 1:]
        rgb = self.rgb.copy()
        rgb[grown & ~on] = INK
        return Image.fromarray(np.dstack([rgb, (grown * 255).astype(np.uint8)]), "RGBA")


def ramp(colour, dark=0.45, steps=(0.62, 0.82, 1.0, 1.22)):
    """Outline colour, then shades from dark to light. Shadows lean blue and lights lean warm."""
    def shade(k):
        warm = (k - 1) * 14
        return tuple(int(np.clip(c * k + s, 0, 255)) for c, s in zip(colour, (warm, 0, -warm)))
    return [tuple(int(c * dark * 0.7 + i * 0.3) for c, i in zip(colour, INK))] + [shade(k) for k in steps]


def polar(angle, length):
    a = math.radians(angle)
    return np.array((math.cos(a) * length, math.sin(a) * length))


def reach(start, end, upper, lower, bend):
    """The middle joint of an arm or leg, bending towards `bend` (1 forward, -1 back)."""
    start, end = np.array(start, float), np.array(end, float)
    gap = end - start
    far = np.hypot(*gap)
    if far > upper + lower - 0.1:
        end = start + gap * (upper + lower - 0.1) / far
        gap, far = end - start, upper + lower - 0.1
    along = (upper**2 - lower**2 + far**2) / (2 * max(far, 0.1))
    side = math.sqrt(max(upper**2 - along**2, 0))
    unit = gap / max(far, 0.1)
    return start + unit * along + np.array((-unit[1], unit[0])) * side * bend, end


def mix(a, b, t):
    out = {}
    for key in a:
        x, y = a[key], b[key]
        out[key] = tuple(p + (q - p) * t for p, q in zip(x, y)) if isinstance(x, tuple) else x + (y - x) * t
    return out


# ---------------------------------------------------------------- people

STAND = dict(hip=(0, 26), lean=3, head=0, right=(10, 30), left=(6, 28), front=(6, 0), rear=(-6, 0),
             blade=28, roll=0, two=1)


def pose(**change):
    return {**STAND, **change}


def stride(phase, long, lift):
    """Where a foot is during a walk or run."""
    a = math.tau * phase
    return (math.cos(a) * long, max(0.0, -math.sin(a)) * lift)


def warrior_poses(spear=False):
    p = {}
    p["idle"] = [
        pose(hip=(0, 26 - b), right=(10, 30 - b * 1.4), left=(6, 28 - b * 1.4), blade=28 - b * 3)
        for b in (0, 0.4, 0.9, 1.2, 0.9, 0.4)
    ]
    carry = dict(right=(-7, 27), left=(8, 34), blade=196, two=0)
    if spear:
        carry = dict(right=(4, 30), left=(12, 33), blade=14, two=1)
    p["walk"] = [
        pose(hip=(0, 25.5 + 0.8 * math.cos(2 * math.tau * i / 8)), lean=5, front=stride(i / 8, 9, 5),
             rear=stride(i / 8 + 0.5, 9, 5), right=(9, 29), left=(5, 27), blade=22)
        for i in range(8)
    ]
    run = []
    for i in range(8):
        swing = math.cos(math.tau * i / 8)
        body = pose(hip=(1, 24 + 1.6 * abs(math.sin(math.tau * i / 8))), lean=20, front=stride(i / 8, 14, 11),
                    rear=stride(i / 8 + 0.5, 14, 11), head=-8)
        body.update(carry)
        if not spear:
            body["left"] = (8 + 5 * -swing, 32 + 3 * swing)
            body["right"] = (-6 + 2 * swing, 27)
        run.append(body)
    p["run"] = run
    air = dict(two=0, right=(-8, 34), left=(9, 40), blade=205)
    p["jump"] = [
        pose(hip=(0, 28), lean=10, front=(8, 12), rear=(-7, 0), **air),
        pose(hip=(0, 30), lean=8, front=(10, 17), rear=(-6, 6), **air),
        pose(hip=(0, 30), lean=6, front=(10, 18), rear=(-4, 10), **{**air, "blade": 190}),
        pose(hip=(0, 30), lean=4, front=(9, 14), rear=(-7, 8), **{**air, "right": (-9, 38), "blade": 170}),
        pose(hip=(0, 30), lean=2, front=(8, 8), rear=(-8, 6), **{**air, "right": (-9, 42), "left": (10, 44), "blade": 155}),
        pose(hip=(0, 29), lean=2, front=(7, 4), rear=(-8, 3), **{**air, "right": (-9, 44), "left": (11, 46), "blade": 145}),
    ]
    step = dict(front=(13, 0), rear=(-10, 0))
    p["cut"] = [
        pose(hip=(-1, 25), lean=-6, right=(-2, 47), left=(1, 45), blade=128),
        pose(hip=(2, 25), lean=6, right=(11, 48), left=(8, 45), blade=72, **step),
        pose(hip=(4, 23), lean=15, right=(19, 33), left=(15, 31), blade=-14, **step),
        pose(hip=(4, 23), lean=17, right=(15, 23), left=(12, 24), blade=-48, **step),
        pose(hip=(3, 24), lean=12, right=(12, 22), left=(8, 24), blade=-58, **step),
    ]
    p["rise"] = [
        pose(hip=(2, 23), lean=14, right=(2, 21), left=(4, 24), blade=-130, **step),
        pose(hip=(4, 23), lean=12, right=(14, 24), left=(11, 25), blade=-38, **step),
        pose(hip=(4, 25), lean=6, right=(19, 38), left=(15, 36), blade=24, **step),
        pose(hip=(3, 26), lean=0, right=(13, 50), left=(10, 47), blade=82, **step),
        pose(hip=(2, 26), lean=-3, right=(7, 51), left=(5, 48), blade=112, **step),
    ]
    wide = dict(front=(16, 0), rear=(-13, 0))
    p["heavy"] = [
        pose(hip=(-3, 22), lean=-10, right=(-8, 44), left=(-4, 44), blade=158, front=(8, 0), rear=(-10, 0)),
        pose(hip=(-1, 25), lean=-10, right=(-4, 52), left=(-1, 50), blade=126, front=(11, 4), rear=(-10, 0)),
        pose(hip=(4, 24), lean=8, right=(13, 50), left=(10, 47), blade=60, **wide),
        pose(hip=(6, 20), lean=22, right=(23, 29), left=(19, 28), blade=-16, **wide),
        pose(hip=(6, 18), lean=28, right=(19, 15), left=(16, 17), blade=-34, **wide),
        pose(hip=(5, 19), lean=24, right=(17, 15), left=(13, 18), blade=-36, **wide),
    ]
    p["throw"] = [
        pose(lean=-8, left=(-9, 42), right=(6, 26), blade=-60, two=0, front=(8, 0), rear=(-8, 0)),
        pose(hip=(2, 25), lean=8, left=(12, 46), right=(2, 25), blade=-80, two=0, front=(11, 0), rear=(-8, 0)),
        pose(hip=(3, 25), lean=14, left=(20, 36), right=(0, 24), blade=-100, two=0, front=(12, 0), rear=(-9, 0)),
    ]
    p["hurt"] = [
        pose(hip=(-3, 25), lean=-18, head=-14, right=(8, 40), left=(-12, 34), blade=70, two=0, front=(7, 0), rear=(-9, 0)),
        pose(hip=(-4, 24), lean=-24, head=-20, right=(5, 42), left=(-15, 32), blade=95, two=0, front=(6, 2), rear=(-10, 0)),
    ]
    p["dead"] = [
        pose(hip=(-3, 24), lean=-16, head=-18, right=(9, 38), left=(-11, 34), blade=60, two=0),
        pose(hip=(-2, 16), lean=6, head=16, right=(11, 24), left=(2, 22), blade=-30, two=0, front=(6, 0), rear=(-13, 0)),
        pose(hip=(-2, 13), lean=26, head=26, right=(15, 14), left=(9, 14), blade=-14, two=0, front=(5, 0), rear=(-15, 1)),
        pose(hip=(-3, 10), lean=52, head=24, right=(21, 8), left=(15, 5), blade=-6, two=0, front=(3, 0), rear=(-18, 1)),
        pose(hip=(-4, 6), lean=76, head=10, right=(25, 3), left=(17, 3), blade=0, two=0, front=(-14, 2), rear=(-24, 1)),
        pose(hip=(-4, 4.5), lean=84, head=4, right=(26, 2), left=(17, 2), blade=0, two=0, front=(-18, 2), rear=(-26, 1)),
    ]
    p["guard"] = [
        pose(hip=(-1, 24), lean=-2, right=(12, 28), left=(9, 26), blade=62, front=(8, 0), rear=(-9, 0)),
        pose(hip=(-2, 23), lean=-4, right=(13, 29), left=(12, 39), blade=80, front=(9, 0), rear=(-10, 0)),
    ]
    p["dash"] = [pose(hip=(2, 20), lean=48, head=-28, right=(-12, 22), left=(-6, 26), blade=184, two=0, front=(8, 6), rear=(-22, 5))]
    p["slide"] = [pose(hip=(-2, 27), lean=-4, head=6, right=(10, 38), left=(-12, 46), blade=60, two=0, front=(-9, 14), rear=(-11, 3))]
    p["thrust"] = [
        pose(hip=(-4, 23), lean=-4, right=(-8, 31), left=(6, 33), blade=2, front=(8, 0), rear=(-11, 0)),
        pose(hip=(-5, 22), lean=-7, right=(-13, 31), left=(3, 33), blade=2, front=(8, 0), rear=(-12, 0)),
        pose(hip=(5, 21), lean=20, right=(10, 32), left=(23, 33), blade=1, **wide),
        pose(hip=(7, 20), lean=24, right=(13, 31), left=(26, 32), blade=0, **wide),
        pose(hip=(4, 22), lean=14, right=(6, 31), left=(19, 32), blade=1, **wide),
    ]
    return p


STEEL = [(60, 70, 96), (120, 134, 160), (190, 204, 222), (232, 240, 250), (255, 255, 255)]
SKIN = ramp((222, 164, 122))
HAIR = ramp((44, 36, 56))
STRAW = ramp((206, 164, 92))
GOLD = ramp((236, 178, 66))
WOOD = ramp((128, 82, 54))


def weapon(c, hand, angle, kind, trail=0):
    if kind == "katana":
        c.line(hand - polar(angle, 6), hand + polar(angle, 3), (60, 44, 74), 2.4)
        c.line(hand + polar(angle, 3) - polar(angle + 90, 2), hand + polar(angle, 3) + polar(angle + 90, 2), (236, 178, 66), 1.8)
        # A slight curve towards the back of the blade.
        points = [hand + polar(angle, 4 + i * 5) + polar(angle + 90, -1.6 * math.sin(math.pi * i / 6)) for i in range(7)]
        for a, b in zip(points, points[1:]):
            c.line(a, b, (206, 218, 236), 2.0)
        for a, b in zip(points[1:], points[2:]):
            c.line(a + polar(angle + 90, 0.5), b + polar(angle + 90, 0.5), (252, 254, 255), 0.6)
    elif kind == "great":
        c.line(hand - polar(angle, 9), hand + polar(angle, 4), (96, 28, 60), 2.6)
        c.line(hand + polar(angle, 4) - polar(angle + 90, 3), hand + polar(angle, 4) + polar(angle + 90, 3), (236, 178, 66), 2)
        points = [hand + polar(angle, 5 + i * 5.6) + polar(angle + 90, -2.2 * math.sin(math.pi * i / 7)) for i in range(8)]
        for a, b in zip(points, points[1:]):
            c.line(a, b, (186, 160, 214), 2.8)
        for a, b in zip(points, points[1:]):
            c.line(a + polar(angle + 90, 0.8), b + polar(angle + 90, 0.8), (244, 226, 255), 0.8)
    elif kind == "short":
        c.line(hand - polar(angle, 3), hand + polar(angle, 2), (40, 34, 50), 2.2)
        c.line(hand + polar(angle, 2), hand + polar(angle, 15), (206, 218, 236), 1.8)
    elif kind == "claws":
        for spread in (-26, 0, 26):
            c.line(hand, hand + polar(angle + spread, 11), (222, 214, 206), 1.2)
    elif kind in ("spear", "naginata"):
        far = 34 if kind == "spear" else 30
        c.line(hand - polar(angle, 18), hand + polar(angle, far), WOOD[2], 2.2)
        c.line(hand - polar(angle, 18) + polar(angle + 90, 0.5), hand + polar(angle, far) + polar(angle + 90, 0.5), WOOD[4], 0.7)
        tip = hand + polar(angle, far)
        if kind == "spear":
            c.plate([tip - polar(angle + 90, 2.2), tip + polar(angle, 11), tip + polar(angle + 90, 2.2)], STEEL, 0.3)
            c.line(tip - polar(angle, 2), tip, (206, 44, 44), 3.4)
        else:
            up = polar(angle + 90, 1)
            c.plate([tip - up * 2, tip + polar(angle, 9) - up * 3, tip + polar(angle, 18) + up * 3,
                     tip + polar(angle, 9) + up * 1.5, tip + up * 2], STEEL, 0.3)
            c.line(tip - polar(angle, 3), tip, (236, 178, 66), 3.6)


def person(c, p, kit):
    hip = np.array(p["hip"], float)
    up = 90 - p["lean"]
    chest = hip + polar(up, 13)
    neck = hip + polar(up, 17.5)
    face = up - p["head"]
    head = neck + polar(face, 6.2)
    ahead = polar(face - 90, 1)
    crown = polar(face, 1)
    cloth, armour, trim, legs = kit["cloth"], kit["armour"], kit["trim"], kit["legs"]
    bulk = kit.get("bulk", 1.0)
    shoulder = chest + polar(up, 1.5)

    if "cape" in kit:
        back = polar(up - 90, 1)
        sway = 3 * math.sin(p["hip"][1]) + p["lean"] * 0.35
        c.plate([neck - back * 1, neck - back * 5, hip - back * (11 + sway) + (0, -8), hip - back * (9 + sway) + (0, -19),
                 hip - back * (2 + sway) + (0, -16), hip - back * 1], kit["cape"])

    def leg(foot, back):
        colour = kit["legs_back"] if back else legs
        start = hip + (-1.2 if back else 1.2, -1)
        knee, end = reach(start, (foot[0], foot[1] + 2.4), 12.5, 12.5, 1)
        baggy = kit.get("baggy", 0)
        c.limb(start, knee, 4.6 * bulk, 3.6 + baggy, colour)
        c.limb(knee, knee + (end - knee) * (0.55 if baggy else 0.8), 3.5 + baggy, (3.8 if baggy else 2.4), colour)
        c.limb(knee + (end - knee) * 0.5, end, 2.3, 2.0, kit["shin"])
        if kit.get("greaves"):
            c.limb(knee + (0.8, -1), knee + (end - knee) * 0.75 + (0.8, 0), 2.3, 1.7, armour)
        c.limb(end + (-1, -0.6), end + (3.4, -1), 1.8, 1.3, kit["shoe"])

    def arm(hand, back):
        start = shoulder + polar(up - 90, -1.5 if back else 0.5)
        elbow, end = reach(start, hand, 9.5, 9.5, -1)
        c.limb(start, elbow, 3.2 * bulk, 2.9, kit["cloth_back"] if back else cloth)
        c.limb(elbow, end, 2.7, 1.9, kit["sleeve"])
        c.ball(end, 1.9, kit["hands"])
        return end

    right, left = np.array(p["right"], float), np.array(p["left"], float)
    # Hands move with the leaning body.
    kind = kit["weapon"]
    if p["two"] > 0.5 and kind in ("katana", "great"):
        left = right - polar(p["blade"], 5)
    arm(left, True)
    if kit.get("sheath"):
        c.line(hip + (2, 2), hip + polar(200, 19), (70, 40, 60), 2.6)
    leg(p["rear"], True)
    leg(p["front"], False)

    # Trunk, belt and the skirt of plates.
    c.limb(hip + polar(up, 2), chest, 5.4 * bulk, 6.6 * bulk, armour)
    across = polar(up - 90, 1)
    for i in range(3):
        at = hip + polar(up, 4.5 + i * 3.4)
        c.line(at - across * 5 * bulk, at + across * 5.4 * bulk, armour[1], 0.8)
    if kit.get("robe"):
        c.line(neck + across * 2, hip + across * 4 + (0, 3), kit["trim"][3], 1.6)
        c.line(neck - across * 1, hip + across * 1 + (0, 6), kit["trim"][2], 1.2)
    skirt = kit.get("skirt", 7)
    kick = (np.array(p["front"]) - np.array(p["rear"]))[0] * 0.10
    c.plate([hip - across * 5.4 * bulk + (0, 2), hip + across * 5.8 * bulk + (0, 2),
             hip + (7.2 * bulk + kick, -skirt), hip + (0, -skirt - 1), hip + (-6.6 * bulk - kick * 0.6, -skirt)], armour)
    if not kit.get("robe"):
        for k in (-3, 0.4, 3.8):
            c.line(hip + (k * 0.9, 1), hip + (k * 1.25, -skirt + 0.5), armour[1], 0.7)
        c.line(hip + (-6 * bulk, -skirt + 0.6), hip + (6.6 * bulk, -skirt + 0.6), trim[3], 1.3)
    c.line(hip - across * 5.4 * bulk + polar(up, 1.6), hip + across * 5.8 * bulk + polar(up, 1.6), trim[2], 2.2)
    c.line(hip - across * 5 * bulk + polar(up, 2.2), hip + across * 2 * bulk + polar(up, 2.2), trim[4], 0.7)

    headgear(c, kit, head, ahead, crown)
    spear = kind in ("spear", "naginata")
    if not spear:
        weapon(c, right, p["blade"], kind)
    else:
        weapon(c, right if p["two"] > 0.5 else right, p["blade"], kind)
    arm(right, False)
    if kit.get("pads"):
        tip = shoulder + polar(up - 90, 0.5)
        c.plate([tip + (-4.5, 3), tip + (4.5, 3), tip + (6, -5), tip + (-5.5, -5)], armour, 0.1)
        for y in (-0.5, -3):
            c.line(tip + (-5, y), tip + (5.2, y), armour[1], 0.7)
        c.line(tip + (-5.4, -4.6), tip + (5.8, -4.6), trim[3], 1.1)


def headgear(c, kit, head, ahead, crown):
    style = kit["style"]
    skin = kit["skin"]
    if style == "hero":
        # A long tail of hair, tied high.
        knot = head - ahead * 4.6 + crown * 4
        c.limb(knot, knot - ahead * 6 - crown * 5, 2.4, 1.6, HAIR)
        c.limb(knot - ahead * 6 - crown * 5, knot - ahead * 7 - crown * 12, 1.6, 0.7, HAIR)
        c.ball(knot, 2.6, HAIR)
    c.ball(head, 5.5, skin)
    eye = head + ahead * 3.0 + crown * 0.4
    if style == "hero":
        c.limb(head - ahead * 2.6 + crown * 1.8, head + ahead * 1.8 + crown * 4.4, 3.8, 2.0, HAIR)
        c.limb(head - ahead * 3.6 - crown * 1.5, head - ahead * 3 + crown * 2, 2.2, 2.6, HAIR)
        c.line(head - ahead * 5.4 + crown * 2.2, head + ahead * 5 + crown * 2.2, kit["trim"][3], 1.8)
        c.line(head - ahead * 5.4 + crown * 2, head - ahead * 9 + crown * 0, kit["trim"][3], 1.4)
        c.line(eye, eye - crown * 1.2, INK, 1.2)
        c.line(eye - ahead * 1.5 + crown * 1.4, eye + ahead * 1.0 + crown * 0.9, INK, 0.7)
    elif style == "ronin":
        c.line(eye - ahead * 0.2, eye + ahead * 0.8, INK, 1.2)
        c.limb(head + ahead * 1.6 - crown * 4, head + ahead * 3 - crown * 3.2, 1.7, 1.2, HAIR)
        c.plate([head - ahead * 11 + crown * 0.6, head + ahead * 11.5 + crown * 0.2, head + crown * 8.6], STRAW)
        c.line(head - ahead * 10.5 + crown * 1, head + ahead * 11 + crown * 0.7, STRAW[1], 1)
        for k in (-6, -2, 2.4, 6.4):
            c.line(head + crown * 8, head + ahead * k + crown * 1.6, STRAW[2], 0.6)
    elif style == "ninja":
        c.ball(head + crown * 0.2, 6, kit["armour"])
        c.limb(head + ahead * 1.6 + crown * 0.8, head + ahead * 4.6 + crown * 0.8, 1.5, 1.3, skin)
        c.line(head + ahead * 3.2 + crown * 1, head + ahead * 4.4 + crown * 0.8, INK, 1.1)
        c.line(head - ahead * 5 + crown * 1.5, head - ahead * 10 - crown * 1, kit["trim"][3], 1.5)
        c.line(head - ahead * 5 + crown * 1, head - ahead * 9 - crown * 4, kit["trim"][2], 1.3)
    elif style == "soldier":
        c.line(eye, eye + ahead * 0.8, INK, 1.2)
        c.limb(head - ahead * 3.6 - crown * 3, head - ahead * 2 + crown * 1, 2, 2, HAIR)
        c.plate([head - ahead * 8.6 + crown * 1.6, head + ahead * 9 + crown * 1.2, head + ahead * 3 + crown * 6.8,
                 head - ahead * 3 + crown * 6.8], kit["armour"], 0.15)
        c.line(head - ahead * 8.4 + crown * 1.9, head + ahead * 8.6 + crown * 1.6, kit["trim"][3], 1.1)
        c.ball(head + ahead * 1.4 + crown * 4.4, 1.3, GOLD)
    elif style == "lantern":
        # An old paper lantern, split open into a mouth.
        paper = kit["paper"]
        low, high = head - crown * 5, head + crown * 9
        c.plate([low - ahead * 4, low + ahead * 5, head + ahead * 8 - crown * 1.5, head + ahead * 2 + crown * 0.5,
                 head - ahead * 7.6], paper)
        c.plate([head - ahead * 7.6 + crown * 1, head + ahead * 2 + crown * 2.4, head + ahead * 9.4 + crown * 4.4,
                 high + ahead * 5.5, high - ahead * 4.5], paper, 0.1)
        c.plate([head - ahead * 4 + crown * 0.8, head + ahead * 2 + crown * 2.2, head + ahead * 9 + crown * 4.2,
                 head + ahead * 7.6 - crown * 1.4, head + ahead * 2 + crown * 0.2], ramp((120, 20, 34)))
        for k in (1.5, 4, 6.5):
            c.line(head + ahead * k + crown * (1.8 + k * 0.25), head + ahead * (k + 0.5) + crown * (0.4 + k * 0.2), (250, 244, 226), 0.9)
        for k in (4.6, 6.8):
            c.line(head - ahead * 6.4 + crown * k, head + ahead * 8 + crown * k, paper[1], 0.6)
        c.line(head + ahead * 3 + crown * 6, head + ahead * 6 + crown * 5.4, INK, 2.2)
        c.line(head + ahead * 4.4 + crown * 5.7, head + ahead * 5.2 + crown * 5.6, (255, 70, 50), 1.3)
        for at in (low, high):
            c.line(at - ahead * 4.4, at + ahead * 5, (54, 36, 44), 2)
        c.line(high, high + crown * 4, (54, 36, 44), 1)
    else:
        demon = style == "shogun"
        mask = kit["mask"]
        # Neck guard, mask, bowl, then horns.
        c.plate([head - ahead * 3 + crown * 2, head - ahead * 9.5 - crown * 4.6, head - ahead * 6 - crown * 6.4,
                 head + ahead * 0.5 - crown * 4], kit["armour"])
        c.line(head - ahead * 5 - crown * 0.5, head - ahead * 8.4 - crown * 4.2, kit["trim"][3], 1)
        c.limb(head + ahead * 2.2 + crown * 0.5, head + ahead * 3 - crown * 3, 3.6, 2.8, mask)
        c.line(head + ahead * 2.2 - crown * 3.2, head + ahead * 5.4 - crown * 2.8, (250, 244, 226), 1.1)
        c.line(head + ahead * 3 + crown * 0.6, head + ahead * 5 + crown * 0.2, kit["eyes"], 1.5)
        c.limb(head - ahead * 1.6 + crown * 3, head + ahead * 1.4 + crown * 3, 5, 4.6, kit["armour"])
        c.plate([head - ahead * 2 + crown * 2.2, head + ahead * 7.6 + crown * 1.2, head + ahead * 5 + crown * 4], kit["trim"], 0.2)
        root = head + ahead * 2.6 + crown * 5.6
        if demon:
            for lean, thick in ((-0.4, 1.7), (1.0, 2.0)):
                a = root + ahead * lean
                b = a + ahead * (1.5 + lean * 3) + crown * 5
                c.limb(a, b, thick, 1.3, GOLD)
                c.limb(b, b + ahead * (-1.5 + lean) + crown * 6, 1.3, 0.5, GOLD)
        else:
            c.limb(root, root + ahead * 5 + crown * 4, 1.8, 0.7, kit["horn"])
            c.limb(root - ahead * 5, root - ahead * 9 + crown * 5, 1.8, 0.7, kit["horn"])


def outfit(cloth, armour, trim, legs, skin=None, **more):
    back = tuple(int(c * 0.72) for c in legs)
    return dict(cloth=ramp(cloth), cloth_back=ramp(tuple(int(c * 0.72) for c in cloth)), armour=ramp(armour),
                trim=ramp(trim), legs=ramp(legs), legs_back=ramp(back), skin=skin or SKIN,
                hands=more.pop("hands", skin or SKIN), sleeve=ramp(more.pop("sleeve", cloth)),
                shin=ramp(more.pop("shin", (92, 80, 98))), shoe=ramp(more.pop("shoe", (70, 52, 60))), **more)


KITS = {
    "samurai": (1.0, outfit((74, 104, 178), (52, 74, 136), (226, 62, 58), (222, 210, 190), baggy=1.4, style="hero",
                            weapon="katana", sheath=True, pads=True, sleeve=(226, 216, 200), skirt=6)),
    "ronin": (1.0, outfit((158, 58, 52), (132, 46, 50), (226, 206, 170), (96, 78, 88), robe=True, baggy=1.0,
                          style="ronin", weapon="katana", skirt=10)),
    "thrower": (1.0, outfit((44, 104, 100), (36, 78, 84), (120, 214, 176), (34, 66, 76), style="ninja", robe=True,
                            weapon="short", skirt=5, shin=(120, 130, 136), sleeve=(120, 130, 136))),
    "spearman": (1.0, outfit((120, 128, 92), (96, 108, 82), (214, 184, 92), (84, 82, 96), style="soldier",
                             weapon="spear", pads=True, greaves=True)),
    "captain": (1.55, outfit((116, 62, 44), (62, 70, 84), (208, 120, 52), (74, 60, 66), style="captain", bulk=1.28,
                             weapon="naginata", pads=True, greaves=True, mask=ramp((186, 52, 44)), eyes=(255, 232, 120),
                             horn=ramp((226, 216, 196)), hands=ramp((120, 74, 62)))),
    "shogun": (1.5, outfit((84, 52, 126), (62, 40, 100), (240, 186, 74), (52, 40, 78), style="shogun", bulk=1.12,
                           weapon="great", pads=True, greaves=True, cape=ramp((156, 32, 58)), mask=ramp((226, 216, 206)),
                           eyes=(255, 60, 60), hands=ramp((70, 58, 84)))),
    "eater": (1.6, outfit((58, 50, 74), (40, 34, 54), (120, 104, 128), (34, 28, 46), style="lantern", robe=True, skirt=13,
                          weapon="claws", cape=ramp((34, 28, 46)), paper=ramp((204, 178, 138)), hands=ramp((196, 188, 184)),
                          sleeve=(44, 38, 58), shin=(150, 142, 146), shoe=(150, 142, 146))),
}


def people():
    for name, (scale, kit) in KITS.items():
        spear = kit["weapon"] in ("spear", "naginata")
        poses = warrior_poses(spear)
        w, h, ground = round(128 * scale / 8) * 8, round(96 * scale / 8) * 8, 0
        ground = h - 6
        rows = []
        for row, count in FRAMES.items():
            frames = poses[row]
            assert len(frames) == count, (row, len(frames))
            if spear and row in ("cut", "rise", "heavy"):
                frames = [{**f, "two": 1} for f in frames]
            strip = Image.new("RGBA", (w * 8, h))
            for i, p in enumerate(frames):
                c = Canvas(w, h, ground, scale)
                person(c, p, kit)
                strip.paste(c.finish(), (i * w, 0))
            rows.append(strip)
        yield name, stack(rows)


# ---------------------------------------------------------------- beasts

BEAST_FRAMES = {"idle": 6, "walk": 8, "run": 6, "bite": 5, "leap": 2, "howl": 3, "hurt": 2, "dead": 4}
BEAST = dict(rump=(-13, 25), chest=(10, 26), head=(23, 34), nose=-14, jaw=6, tail=150,
             ff=(12, 0), fb=(7, 0), hf=(-12, 0), hb=(-17, 0))


def beast(**change):
    return {**BEAST, **change}


def beast_poses():
    p = {"idle": [
        beast(chest=(10, 26 - b), head=(23, 34 - b * 1.6), tail=150 + b * 9) for b in (0, 0.4, 0.8, 1, 0.8, 0.4)
    ]}

    def paw(base, phase, long, lift):
        x, y = stride(phase, long, lift)
        return base + x, y

    p["walk"] = [
        beast(rump=(-13, 24.6 + 0.6 * math.sin(math.tau * i / 4)), head=(24, 31 - 0.8 * math.cos(math.tau * i / 4)), nose=-20,
              tail=165, ff=paw(11, i / 8, 7, 5), fb=paw(9, i / 8 + 0.5, 7, 5), hf=paw(-13, i / 8 + 0.75, 7, 5),
              hb=paw(-15, i / 8 + 0.25, 7, 5))
        for i in range(8)
    ]
    run = []
    for i in range(6):
        a = math.tau * i / 6
        bunch, rise = math.cos(a), max(0, math.sin(a))
        run.append(beast(
            rump=(-14 + bunch * -1.5, 23 + rise * 4), chest=(11 + bunch * 1.5, 24 + rise * 2), head=(26 + bunch * 2, 29 + rise),
            nose=-8, tail=178 + 14 * math.sin(a), ff=(12 + bunch * 15, 1 + rise * 7), fb=(8 + bunch * 14, rise * 5),
            hf=(-13 - bunch * 14, 1 + rise * 6), hb=(-17 - bunch * 13, rise * 8)))
    p["run"] = run
    p["bite"] = [
        beast(rump=(-15, 23), chest=(6, 22), head=(17, 29), nose=-4, jaw=10, tail=170, ff=(12, 0), fb=(6, 0)),
        beast(rump=(-17, 22), chest=(3, 21), head=(13, 30), nose=6, jaw=22, tail=178, ff=(11, 0), fb=(5, 0)),
        beast(rump=(-9, 25), chest=(15, 28), head=(29, 34), nose=-6, jaw=44, tail=145, ff=(24, 9), fb=(17, 3)),
        beast(rump=(-7, 24), chest=(17, 24), head=(32, 27), nose=-20, jaw=8, tail=140, ff=(26, 0), fb=(18, 0)),
        beast(rump=(-9, 24), chest=(14, 24), head=(28, 28), nose=-18, jaw=4, tail=150, ff=(19, 0), fb=(12, 0)),
    ]
    p["leap"] = [
        beast(rump=(-13, 26), chest=(12, 34), head=(25, 41), nose=10, jaw=30, tail=205, ff=(27, 24), fb=(22, 20), hf=(-24, 4), hb=(-29, 7)),
        beast(rump=(-13, 32), chest=(12, 28), head=(25, 30), nose=-18, jaw=38, tail=160, ff=(26, 8), fb=(20, 5), hf=(-20, 20), hb=(-25, 17)),
    ]
    p["howl"] = [
        beast(rump=(-13, 22), chest=(8, 25), head=(18, 38), nose=30, jaw=12, tail=165),
        beast(rump=(-13, 20), chest=(7, 26), head=(13, 43), nose=62, jaw=24, tail=172),
        beast(rump=(-13, 20), chest=(7, 26), head=(12, 43.6), nose=68, jaw=30, tail=176),
    ]
    p["hurt"] = [
        beast(rump=(-15, 22), chest=(6, 25), head=(15, 36), nose=24, jaw=30, tail=215, ff=(14, 5), fb=(9, 0)),
        beast(rump=(-16, 21), chest=(4, 24), head=(12, 36), nose=34, jaw=34, tail=225, ff=(12, 8), fb=(8, 1)),
    ]
    p["dead"] = [
        beast(rump=(-15, 18), chest=(7, 21), head=(18, 27), nose=0, jaw=24, tail=200),
        beast(rump=(-15, 11), chest=(8, 13), head=(21, 15), nose=-14, jaw=16, tail=192, ff=(20, 0), fb=(14, 0), hf=(-6, 0), hb=(-24, 0)),
        beast(rump=(-15, 8), chest=(8, 9), head=(21, 7), nose=-10, jaw=12, tail=184, ff=(24, 1), fb=(19, 0), hf=(-2, 1), hb=(-7, 0)),
        beast(rump=(-15, 7.5), chest=(8, 8), head=(21, 5), nose=-4, jaw=12, tail=180, ff=(25, 1), fb=(20, 0), hf=(-1, 1), hb=(-6, 0)),
    ]
    return p


def wolf(c, p, coat):
    fur, dark, pale, mark = coat["fur"], coat["dark"], coat["pale"], coat["mark"]
    rump, chest, head = (np.array(p[k], float) for k in ("rump", "chest", "head"))
    along = (chest - rump) / np.hypot(*(chest - rump))
    over = np.array((-along[1], along[0]))

    def leg(start, paw, back, hind):
        colour = dark if back else fur
        knee, end = reach(start, (paw[0], paw[1] + 1.8), 11, 12.5, 1 if hind else -1)
        c.limb(start, knee, 4.8 if hind else 4, 2.5, colour)
        c.limb(knee, end, 2.4, 1.5, colour)
        c.limb(end + (-0.6, -0.3), end + (2.2, -0.6), 1.7, 1.2, pale if not back else dark)

    root = rump - along * 5 + over * 3
    fan = coat.get("tails", 1)
    for i in reversed(range(fan)):
        turn = p["tail"] - 22 * (fan - 1) / 2 + i * 22
        bend = root + polar(turn, 9)
        tip = bend + polar(turn - 26, 10)
        c.limb(root, bend, 2.4, 3.6, dark if i % 2 else fur)
        c.limb(bend, tip, 3.6, 0.7, mark if fan > 1 else dark)
    leg(chest + (-1, -2), p["fb"], True, False)
    leg(rump + (-2, 0), p["hb"], True, True)
    c.limb(rump, chest, 7, 8.6, fur)
    c.limb(rump + along * 5 - over * 4, chest - over * 5, 2.4, 3.6, pale)
    c.limb(rump + over * 4.5 - along * 2, chest + over * 6, 2, 3, dark)
    leg(rump + (1, 0), p["hf"], False, True)
    leg(chest + (2, -2), p["ff"], False, False)
    # Neck and a ruff of fur.
    c.limb(chest + over * 2, head, 7.6, 5, fur)
    ruff = coat.get("mane", 1)
    for k in np.linspace(0, 1, 4 + 2 * (ruff > 1)):
        at = chest * (1 - k) + head * k + over * (5.6 - 1.4 * k)
        back = polar(math.degrees(math.atan2(along[1], along[0])) + 140, 7.5 * ruff)
        c.plate([at + along * 3, at + back, at - along * 3 - over], dark if ruff == 1 else mark)
    ahead, crown = polar(p["nose"], 1), polar(p["nose"] + 90, 1)
    for side, shade in ((-1.6, dark), (1.0, fur)):
        ear = head + ahead * (side - 1) + crown * 3.4
        c.plate([ear - ahead * 2, ear + crown * 8 - ahead * 1.6, ear + ahead * 2], shade)
    jaw = polar(p["nose"] - p["jaw"], 1)
    if p["jaw"] > 9:
        c.limb(head + ahead * 2 - crown * 1, head + ahead * 8 - crown * 2, 2, 1.4, ramp((150, 30, 44)))
    c.limb(head - crown * 2, head + jaw * 8.4 - crown * 2.6, 2.4, 1.1, pale)
    c.ball(head, 5.4, fur)
    c.limb(head + ahead * 2, head + ahead * 9.6, 3.8, 2.1, fur)
    c.limb(head + ahead * 9.4 + crown * 0.9, head + ahead * 10.4 + crown * 0.9, 1.2, 1.0, ramp((40, 30, 44)))
    if p["jaw"] > 9:
        for k in (5, 8):
            c.line(head + ahead * k - crown * 1.6, head + ahead * k - crown * 3.6, (250, 246, 236), 1)
    c.line(head + ahead * 2.4 + crown * 1.6, head + ahead * 4.2 + crown * 1.0, coat["eyes"], 1.5)
    if fan > 1:
        c.line(head - ahead * 2 + crown * 3.4, head + ahead * 5 + crown * 2.6, mark[3], 1.4)
        c.line(head - ahead * 3 + crown * 0.4, head + ahead * 0.4 - crown * 0.6, mark[3], 1.2)
        for k in (0.2, 0.5, 0.8):
            at = rump * (1 - k) + chest * k
            c.line(at + over * 6, at - over * 1 + along * 3, mark[3], 1.4)


COATS = {
    "wolf": (1.0, dict(fur=ramp((112, 118, 138)), dark=ramp((70, 72, 94)), pale=ramp((184, 186, 196)), mark=ramp((60, 60, 80)), eyes=(255, 214, 90))),
    "red_wolf": (1.05, dict(fur=ramp((168, 74, 56)), dark=ramp((98, 38, 46)), pale=ramp((226, 172, 130)), mark=ramp((90, 30, 40)), eyes=(255, 240, 150))),
    "okami": (2.0, dict(fur=ramp((226, 226, 240)), dark=ramp((160, 164, 196)), pale=ramp((250, 248, 250)), mark=ramp((206, 40, 52)), eyes=(255, 60, 60),
                        tails=5, mane=1.7)),
}


def beasts():
    for name, (scale, coat) in COATS.items():
        w, h = round(104 * scale / 8) * 8, round(64 * scale / 8) * 8
        poses, rows = beast_poses(), []
        for row, count in BEAST_FRAMES.items():
            assert len(poses[row]) == count, row
            strip = Image.new("RGBA", (w * 8, h))
            for i, p in enumerate(poses[row]):
                c = Canvas(w, h, h - 6, scale)
                wolf(c, p, coat)
                strip.paste(c.finish(), (i * w, 0))
            rows.append(strip)
        yield name, stack(rows)


def crow():
    """Six wing beats, then the folded dive. Drawn around its middle."""
    coat, wing, beak = ramp((58, 52, 78)), ramp((40, 36, 60)), ramp((226, 160, 60))
    strip = Image.new("RGBA", (56 * 7, 48))
    for i in range(7):
        c = Canvas(56, 48, 24, stands=False)
        dive = i == 6
        beat = math.sin(math.tau * i / 6)
        for side, shade in ((-1, wing), (1, coat)):
            root = np.array((1.0 + side, 2.0))
            mid = root + polar(168 if dive else 172 - beat * 55, 9)
            tip = mid + polar(176 if dive else 180 - beat * 66, 12)
            if side < 0:
                mid, tip = mid + (3, 1), tip + (5, 2)
            c.plate([root + (5, 0), mid, tip, tip + (4, 0), mid + (7, 0), root + (-7, 0)], shade)
        c.plate([(-6, 1), (-18, 3), (-19, -1), (-7, -3)], wing)
        c.limb((-6, 0), (5, 0.5), 4, 5, coat)
        c.ball((10, 3), 4, coat)
        c.plate([(12.5, 5), (20, 1.5), (12.5, 1)], beak)
        c.line((10.6, 4), (11.6, 4), (255, 70, 70), 1.5)
        strip.paste(c.finish(), (i * 56, 0))
    yield "crow", strip


def stack(rows):
    w, h = rows[0].size
    sheet = Image.new("RGBA", (w, h * len(rows)))
    for i, strip in enumerate(rows):
        sheet.paste(strip, (0, i * h))
    return sheet


def everyone():
    yield from people()
    yield from beasts()
    yield from crow()
