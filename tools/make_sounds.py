"""Membuat efek suara (WAV mono 22 kHz) ke assets/sfx/. Jalankan: python3 tools/make_sounds.py
Semua suara dibuat dari gelombang sederhana, jadi tidak ada aset berhak cipta."""
import math
import os
import random
import struct
import wave

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "assets", "sfx")
os.makedirs(OUT, exist_ok=True)
SR = 22050
rnd = random.Random(11)


def osc(kind, ph):
    ph %= 1.0
    if kind == "sine":
        return math.sin(ph * 2 * math.pi)
    if kind == "square":
        return 1.0 if ph < 0.5 else -1.0
    if kind == "saw":
        return 2.0 * ph - 1.0
    if kind == "tri":
        return 4.0 * abs(ph - 0.5) - 1.0
    raise ValueError(kind)


def tone(f0, f1, dur, kind="square", vol=0.5, attack=0.005, curve=2.0):
    """Nada yang meluncur dari f0 ke f1 dengan redaman."""
    n = int(SR * dur)
    out = []
    ph = 0.0
    for i in range(n):
        t = i / n
        f = f0 + (f1 - f0) * t
        ph += f / SR
        env = min(1.0, i / max(1, attack * SR)) * (1.0 - t) ** curve
        out.append(osc(kind, ph) * vol * env)
    return out


def noise(dur, vol=0.5, lp=0.3, hp=0.0, curve=2.0, sweep=0.0, attack=0.003):
    """Desis/derau. lp = seberapa 'gelap' (0..1, kecil = gelap). sweep mengubah lp sepanjang waktu."""
    n = int(SR * dur)
    out = []
    y = 0.0
    prev = 0.0
    for i in range(n):
        t = i / n
        a = max(0.01, min(1.0, lp + sweep * t))
        x = rnd.uniform(-1, 1)
        y += a * (x - y)
        v = y
        if hp > 0:
            v = y - prev * hp
            prev = y
        env = min(1.0, i / max(1, attack * SR)) * (1.0 - t) ** curve
        out.append(v * vol * env)
    return out


def mix(*parts):
    n = max(len(p) for p in parts)
    out = [0.0] * n
    for p in parts:
        for i, v in enumerate(p):
            out[i] += v
    return out


def seq(*parts, gap=0.0):
    out = []
    for p in parts:
        out += p + [0.0] * int(SR * gap)
    return out


def save(name, samples):
    peak = max(0.001, max(abs(v) for v in samples))
    scale = min(1.0, 0.92 / peak)
    with wave.open(os.path.join(OUT, name + ".wav"), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(b"".join(struct.pack("<h", int(max(-1, min(1, v * scale)) * 32767)) for v in samples))


save("shoot", mix(tone(700, 180, 0.10, "square", 0.4), noise(0.05, 0.25, 0.6)))
save("harpoon", mix(noise(0.22, 0.45, 0.25, sweep=0.5, curve=1.5), tone(320, 140, 0.18, "saw", 0.25)))
save("whirl", mix(noise(0.28, 0.4, 0.12, curve=1.2), tone(260, 420, 0.26, "sine", 0.3, curve=1.0)))
save("bolt", mix(noise(0.20, 0.6, 0.9, hp=0.9, curve=3.0), tone(1100, 90, 0.16, "saw", 0.35, curve=2.5)))
save("boom", mix(noise(0.38, 0.8, 0.18, curve=2.0), tone(110, 38, 0.32, "sine", 0.7, curve=1.6)))
save("sword", mix(noise(0.24, 0.55, 0.15, sweep=0.7, curve=1.8, attack=0.04), tone(500, 1500, 0.18, "sine", 0.12, curve=1.0)))
save("kill", tone(520, 260, 0.07, "tri", 0.5))
save("pickup", seq(tone(880, 880, 0.04, "square", 0.3, curve=1.0), tone(1320, 1320, 0.05, "square", 0.3, curve=1.5)))
save("heal", seq(*[tone(f, f, 0.07, "tri", 0.5, curve=1.0) for f in (523, 659, 784, 1047)]))
save("hurt", mix(tone(220, 70, 0.24, "saw", 0.5), noise(0.18, 0.5, 0.35)))
save("levelup", seq(*[tone(f, f, 0.10, "square", 0.32, curve=0.8) for f in (523, 659, 784, 1047)], tone(1047, 1047, 0.28, "square", 0.32, curve=1.4)))
save("boost", mix(noise(0.38, 0.5, 0.2, sweep=0.6, curve=1.4, attack=0.06), tone(180, 520, 0.34, "saw", 0.18, curve=1.2)))
save("click", tone(760, 620, 0.04, "square", 0.35, curve=1.2))
save("win", seq(*[tone(f, f, 0.14, "square", 0.32, curve=0.8) for f in (523, 659, 784)], tone(1047, 1047, 0.5, "square", 0.32, curve=1.2)))
save("lose", seq(tone(392, 330, 0.22, "saw", 0.4, curve=1.0), tone(330, 262, 0.22, "saw", 0.4, curve=1.0), tone(262, 130, 0.5, "saw", 0.4, curve=1.0)))
print("selesai ->", os.path.abspath(OUT))
