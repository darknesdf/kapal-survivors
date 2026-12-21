#!/usr/bin/env python3
"""Bikin semua sprite pixel art game ini.

Jalankan dari folder proyek:  python3 tools/make_sprites.py
Hasilnya masuk ke assets/sprites/. Mau ganti gambar? Timpa saja file PNG-nya
dengan gambarmu sendiri (nama dan ukuran boleh beda, kode tidak peduli ukuran).
"""
import math
import os

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "assets", "sprites")
os.makedirs(OUT, exist_ok=True)


def c(h, a=255):
    h = h.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), a)


def save(img, name):
    img.save(os.path.join(OUT, name))


def from_halves(rows, pal):
    """Tiap baris = separuh kiri (8 karakter), dicerminkan jadi 16 piksel lebar."""
    img = Image.new("RGBA", (16, len(rows)), (0, 0, 0, 0))
    px = img.load()
    for y, half in enumerate(rows):
        assert len(half) == 8, (y, half)
        for x, ch in enumerate(half + half[::-1]):
            if ch != ".":
                px[x, y] = pal[ch]
    return img


def from_rows(rows, pal):
    w = len(rows[0])
    img = Image.new("RGBA", (w, len(rows)), (0, 0, 0, 0))
    px = img.load()
    for y, row in enumerate(rows):
        assert len(row) == w, (y, row)
        for x, ch in enumerate(row):
            if ch != ".":
                px[x, y] = pal[ch]
    return img


# ---------------------------------------------------------------- kapal
SHIP = [
    ".......k",
    "......kb",
    ".....kbl",
    ".....kbl",
    "....kbll",
    "....kbll",
    "...kbbll",
    "...kbgll",
    "...kbwwr",
    "...kbwsw",
    "...kbwwd",
    "...kbwsw",
    "...kbwww",
    "...kbgll",
    "...kbbll",
    "....kbll",
    "....kbll",
    "....kbbl",
    ".....kbb",
    ".....kbb",
    "......kb",
    "......kb",
    ".......k",
    ".......k",
]
ship_pal = {
    "k": c("#3b2314"), "b": c("#8a5a2b"), "l": c("#c9954f"), "w": c("#f4f1e8"),
    "s": c("#bfc7d1"), "d": c("#2a2a2a"), "g": c("#5b5f66"), "r": c("#d63a3a"),
}
pirate_pal = {
    "k": c("#151515"), "b": c("#3d3d4d"), "l": c("#5a3b24"), "w": c("#2b2b33"),
    "s": c("#444452"), "d": c("#888888"), "g": c("#777777"), "r": c("#e8e8e8"),
}
save(from_halves(SHIP, ship_pal), "ship.png")
save(from_halves(SHIP, pirate_pal), "pirate.png")

# ---------------------------------------------------------------- hiu
SHARK = [
    ".......k",
    "......ka",
    ".....kaa",
    ".....kaa",
    "....kaaa",
    "...kaeaa",
    "...kaaaa",
    "..kaaaah",
    ".kaaaahh",
    "kaaaaaah",
    ".kaaaaak",
    "..kaaaak",
    "...kaaak",
    "....kaaa",
    ".....kaa",
    "......ka",
    ".....kaa",
    "....kaak",
    "...kaak.",
    "...kk...",
]
shark_pal = {"k": c("#1d3550"), "a": c("#5f86ad"), "h": c("#8fb2d1"), "e": c("#111111")}
save(from_halves(SHARK, shark_pal), "shark.png")

# ---------------------------------------------------------------- ubur-ubur
JELLY = [
    "....qqqq",
    "..qqPPPP",
    ".qPPPPpp",
    ".qPPPppp",
    "qPPppppp",
    "qPppeppp",
    "qppppppp",
    "qqpppppp",
    ".qqqqqqq",
    "..q.p.q.",
    "..p.q.p.",
    "..q.p.q.",
    "...p.q.p",
    "..q.p.q.",
    "...q.p..",
    "..q.....",
]
jelly_pal = {"p": c("#d97ae0"), "P": c("#f2bff5"), "q": c("#7a3a8c"), "e": c("#1a1a1a")}
save(from_halves(JELLY, jelly_pal), "jelly.png")


# ---------------------------------------------------------------- kraken
def kraken():
    S = 64
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    body, dark, hi = c("#8e2d5e"), c("#4a1230"), c("#c25a8d")
    cx = cy = 32
    for i in range(8):
        a = i * math.tau / 8 + 0.2
        for outline in (True, False):
            for t in range(0, 30):
                ang = a + 0.45 * math.sin(t * 0.4 + i * 1.3)
                r = 10 + t * 0.78
                x, y = cx + math.cos(ang) * r, cy + math.sin(ang) * r
                rad = max(1.2, 4.6 - t * 0.14) + (1 if outline else 0)
                d.ellipse([x - rad, y - rad, x + rad, y + rad], fill=dark if outline else body)
    d.ellipse([cx - 14, cy - 14, cx + 14, cy + 14], fill=dark)
    d.ellipse([cx - 12, cy - 12, cx + 12, cy + 12], fill=body)
    d.ellipse([cx - 9, cy - 10, cx - 2, cy - 4], fill=hi)
    for sx in (-6, 6):
        d.ellipse([cx + sx - 4, cy - 5, cx + sx + 4, cy + 3], fill=c("#f5f0e0"))
        d.ellipse([cx + sx - 2, cy - 3, cx + sx + 2, cy + 1], fill=c("#111111"))
    d.rectangle([cx - 4, cy + 7, cx + 4, cy + 8], fill=dark)
    return img


save(kraken(), "kraken.png")

# ---------------------------------------------------------------- peluru
save(from_rows([".dd.", "dhdd", "dddd", ".dd."], {"d": c("#2b2b2b"), "h": c("#8a8a8a")}), "ball.png")
HARP = (
    ["..t..", ".ttt."] + ["..s.."] * 9 + [".rsr.", ".r.r.", "r...r"]
)
save(from_rows(HARP, {"t": c("#e0e6ee"), "s": c("#b07a3c"), "r": c("#d63a3a")}), "harpoon.png")
save(
    from_rows(
        ["..hh..", ".hwwa.", "hwwwwa", "hwwwaa", ".haaa.", "..aa.."],
        {"h": c("#ffffff"), "w": c("#dff4ff"), "a": c("#8fc4ea")},
    ),
    "pearl.png",
)


# ---------------------------------------------------------------- jangkar
def anchor(size=12):
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    s = size / 12.0

    def P(v):
        return round(v * s)

    for off, col in ((1, c("#3a4350")), (0, c("#cfd6de"))):
        d.ellipse([P(4) + off, P(0) + off, P(7) + off, P(3) + off], outline=col)
        d.line([P(5.5) + off, P(3) + off, P(5.5) + off, P(10) + off], fill=col)
        d.line([P(3) + off, P(4.5) + off, P(8) + off, P(4.5) + off], fill=col)
        d.line([P(1) + off, P(7) + off, P(5.5) + off, P(10) + off], fill=col)
        d.line([P(10) + off, P(7) + off, P(5.5) + off, P(10) + off], fill=col)
    return img


save(anchor(12), "anchor.png")


# ---------------------------------------------------------------- pusaran
def whirl(size=32):
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    cols = [c("#bfe9ff", 235), c("#7fcdf5", 220), c("#4fb0e6", 210)]
    mid = size / 2
    k = size / 32.0
    for arm in range(3):
        for t in range(0, 36):
            r = t * 0.44 * k
            ang = t * 0.35 + arm * math.tau / 3
            x, y = mid + math.cos(ang) * r, mid + math.sin(ang) * r
            rad = max(0.6, (1.7 - t * 0.02) * k)
            d.ellipse([x - rad, y - rad, x + rad, y + rad], fill=cols[arm])
    d.ellipse([mid - 2 * k, mid - 2 * k, mid + 2 * k, mid + 2 * k], fill=c("#164a73"))
    return img


save(whirl(32), "whirl.png")

# ---------------------------------------------------------------- ombak
import random

BASE = c("#1f6a96")
for v in range(4):
    rnd = random.Random(1000 + v)
    img = Image.new("RGBA", (32, 32), BASE)
    px = img.load()
    for _ in range(14):
        px[rnd.randrange(32), rnd.randrange(32)] = c("#1b6290")
    if v > 0:
        for _ in range(2 + v):
            x, y = rnd.randrange(32), rnd.randrange(3, 30)
            col = c("#3a93c2") if rnd.random() < 0.6 else c("#63b0d8")
            for k, (dx, dy) in enumerate([(0, 0), (1, 0), (2, 0), (3, -1), (4, -1), (5, 0), (6, 0)]):
                px[(x + dx) % 32, y + dy] = col
    save(img, f"water{v}.png")

# ---------------------------------------------------------------- joystick
base = Image.new("RGBA", (48, 48), (0, 0, 0, 0))
d = ImageDraw.Draw(base)
d.ellipse([0, 0, 47, 47], fill=c("#ffffff", 40), outline=c("#ffffff", 140), width=2)
save(base, "joy_base.png")
knob = Image.new("RGBA", (20, 20), (0, 0, 0, 0))
d = ImageDraw.Draw(knob)
d.ellipse([0, 0, 19, 19], fill=c("#ffffff", 150), outline=c("#ffffff", 220), width=1)
save(knob, "joy_knob.png")

# ---------------------------------------------------------------- ikon kartu upgrade (16x16)
ic = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
d = ImageDraw.Draw(ic)
d.line([3, 12, 11, 5], fill=c("#4a4f57"), width=4)
d.line([3, 12, 11, 5], fill=c("#6b717b"), width=1)
d.ellipse([12, 2, 15, 5], fill=c("#2b2b2b"))
d.ellipse([2, 10, 7, 15], fill=c("#8a5a2b"), outline=c("#3b2314"))
save(ic, "icon_cannon.png")

ic = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
d = ImageDraw.Draw(ic)
d.line([3, 13, 12, 4], fill=c("#b07a3c"), width=2)
d.polygon([(11, 1), (15, 5), (10, 5)], fill=c("#e0e6ee"))
d.polygon([(11, 1), (14, 4), (13, 5), (10, 3)], fill=c("#e0e6ee"))
d.line([2, 12, 4, 14], fill=c("#d63a3a"), width=2)
save(ic, "icon_harpoon.png")

ic = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
ic.paste(anchor(12), (2, 2))
save(ic, "icon_anchor.png")

save(whirl(16), "icon_whirl.png")

ic = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
d = ImageDraw.Draw(ic)
d.polygon([(8, 1), (8, 11), (14, 11)], fill=c("#f4f1e8"))
d.polygon([(8, 3), (8, 11), (3, 11)], fill=c("#bfc7d1"))
d.line([8, 0, 8, 12], fill=c("#5a3b24"))
d.polygon([(2, 12), (14, 12), (12, 15), (4, 15)], fill=c("#8a5a2b"), outline=c("#3b2314"))
save(ic, "icon_sail.png")

HEART = [
    "........",
    "..kkk...",
    ".krrrk..",
    "krhrrrk.",
    "krhrrrrk",
    "krrrrrrr",
    ".krrrrrr",
    "..krrrrr",
    "...krrrr",
    "....krrr",
    ".....krr",
    "......kr",
    ".......k",
    "........",
    "........",
    "........",
]
save(from_halves(HEART, {"k": c("#5a1010"), "r": c("#e03a3a"), "h": c("#ff9a9a")}), "icon_hull.png")

ic = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
d = ImageDraw.Draw(ic)
d.rectangle([3, 2, 6, 11], fill=c("#d63a3a"))
d.rectangle([9, 2, 12, 11], fill=c("#d63a3a"))
d.rectangle([3, 10, 12, 13], fill=c("#d63a3a"))
d.rectangle([6, 6, 9, 10], fill=(0, 0, 0, 0))
d.rectangle([3, 2, 6, 4], fill=c("#dfe5ec"))
d.rectangle([9, 2, 12, 4], fill=c("#dfe5ec"))
save(ic, "icon_net.png")

# ---------------------------------------------------------------- kepiting
CRAB = [
    "kk......",
    "krk.....",
    "krrk.kkk",
    ".krkkrrr",
    "..krrhrr",
    "k.krrerr",
    ".kkrrrrr",
    "k.krrrrr",
    ".kkrrrrr",
    "k..krrrr",
    "....kkkk",
]
crab_pal = {"k": c("#5a1a10"), "r": c("#e0583a"), "h": c("#f58f6a"), "e": c("#111111")}
save(from_halves(CRAB, crab_pal), "crab.png")

# ---------------------------------------------------------------- petir (kilatan + ikon)
bolt = Image.new("RGBA", (12, 44), (0, 0, 0, 0))
d = ImageDraw.Draw(bolt)
zig = [(7, 0), (3, 14), (7, 14), (2, 28), (6, 28), (4, 43)]
d.line(zig, fill=c("#f5d33a"), width=4)
d.line(zig, fill=c("#fffbd0"), width=1)
save(bolt, "bolt.png")

ic = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
d = ImageDraw.Draw(ic)
d.polygon([(9, 0), (3, 9), (7, 9), (5, 15), (13, 5), (9, 5), (11, 0)], fill=c("#f5d33a"), outline=c("#8a6a10"))
d.line([8, 2, 5, 8], fill=c("#fffbd0"))
save(ic, "icon_bolt.png")

# ---------------------------------------------------------------- ranjau (di laut + ikon)
mine = Image.new("RGBA", (14, 14), (0, 0, 0, 0))
d = ImageDraw.Draw(mine)
for a, b in [(7, 0), (7, 13), (0, 7), (13, 7), (2, 2), (11, 2), (2, 11), (11, 11)]:
    d.rectangle([a, b, a + 0, b + 0], fill=c("#c9d1d9"))
d.ellipse([2, 2, 11, 11], fill=c("#2b2f36"), outline=c("#12151a"))
d.rectangle([4, 4, 5, 5], fill=c("#7a8594"))
d.rectangle([6, 6, 7, 7], fill=c("#e03a3a"))
save(mine, "mine.png")

ic = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
d = ImageDraw.Draw(ic)
for a, b in [(7, 0), (7, 15), (0, 7), (15, 7), (2, 2), (13, 2), (2, 13), (13, 13)]:
    d.rectangle([a, b, a + 1, b + 1], fill=c("#c9d1d9"))
d.ellipse([3, 3, 12, 12], fill=c("#2b2f36"), outline=c("#12151a"))
d.rectangle([5, 5, 6, 6], fill=c("#7a8594"))
d.rectangle([7, 7, 8, 8], fill=c("#e03a3a"))
save(ic, "icon_mine.png")

# ---------------------------------------------------------------- ledakan ranjau (32x32)
boom = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
bp = boom.load()
for y in range(32):
    for x in range(32):
        dx, dy = x - 15.5, y - 15.5
        r = math.hypot(dx, dy)
        ang = math.atan2(dy, dx)
        edge = 14.5 + 1.5 * math.sin(ang * 7)
        if r < edge:
            if r < edge * 0.35:
                bp[x, y] = c("#fff6c8")
            elif r < edge * 0.65:
                bp[x, y] = c("#ffc83a")
            elif r < edge * 0.88:
                bp[x, y] = c("#ef7b2a")
            else:
                bp[x, y] = c("#a33a1a")
save(boom, "boom.png")

# ---------------------------------------------------------------- pedang: kibasan, ombak, ikon
def crescent(w, h, outer, inner, colors):
    """Bulan sabit menghadap ke atas. outer/inner = (cx, cy, r). colors = (tepi, badan, gelap)."""
    img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    px = img.load()
    for y in range(h):
        for x in range(w):
            ox, oy, orr = outer
            ix, iy, ir = inner
            do = ((x - ox) ** 2 + (y - oy) ** 2) ** 0.5
            di = ((x - ix) ** 2 + (y - iy) ** 2) ** 0.5
            if do <= orr and di > ir:
                edge = orr - do
                if edge < 1.6:
                    px[x, y] = c(colors[0])
                elif di - ir < 2.0:
                    px[x, y] = c(colors[2])
                else:
                    px[x, y] = c(colors[1])
    return img

save(crescent(40, 20, (19.5, 19.5, 19.5), (19.5, 25.0, 17.0), ("#ffffff", "#bfe3ff", "#7fb8e8")), "slash.png")
save(crescent(24, 12, (11.5, 11.5, 11.5), (11.5, 16.5, 10.0), ("#ffffff", "#7cc8f0", "#3a93c2")), "wave.png")

ic = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
d = ImageDraw.Draw(ic)
d.line([(13, 2), (5, 10)], fill=c("#7a8594"), width=4)
d.line([(13, 2), (5, 10)], fill=c("#e3e9f0"), width=2)
d.line([(3, 7), (8, 12)], fill=c("#d6a93a"), width=2)
d.line([(5, 10), (2, 13)], fill=c("#6b3f1d"), width=2)
d.rectangle([1, 13, 2, 14], fill=c("#d6a93a"))
save(ic, "icon_sword.png")

# ---------------------------------------------------------------- ikon aplikasi Android
os.makedirs(os.path.join(HERE, "..", "android", "app", "src", "main", "res", "mipmap-xxxhdpi"), exist_ok=True)
icon = Image.new("RGBA", (192, 192), BASE)
px = icon.load()
rnd = random.Random(7)
for _ in range(220):
    x, y = rnd.randrange(192), rnd.randrange(192)
    px[x, y] = c("#3a93c2")
ship = Image.open(os.path.join(OUT, "ship.png")).resize((16 * 6, 24 * 6), Image.NEAREST)
ship = ship.rotate(-35, resample=Image.NEAREST, expand=True)
icon.alpha_composite(ship, ((192 - ship.width) // 2, (192 - ship.height) // 2))
icon.save(os.path.join(HERE, "..", "android", "app", "src", "main", "res", "mipmap-xxxhdpi", "ic_launcher.png"))

print("selesai ->", os.path.abspath(OUT))
