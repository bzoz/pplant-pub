# Robi dzwieki gry z samej matematyki: bez nagran i bez modeli, wiec wolno je dowolnie rozdawac.
# python tools/synteza.py [katalog]      (potrzebne: numpy, ffmpeg)
import os
import subprocess
import sys

import numpy as np

SR = 48000
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "assets", "dzwieki")
TAU = 2 * np.pi


def t(secs):
    return np.arange(round(secs * SR)) / SR


def noise(rng, n, lo, hi, tilt=0.0):
    """Szum w pasmie lo..hi. Liczony widmem, wiec koniec sam pasuje do poczatku i petla nie ma szwu."""
    f = np.fft.rfftfreq(n, 1 / SR)
    s = np.fft.rfft(rng.standard_normal(n))
    f[0] = 1
    s *= 1 / np.sqrt(1 + (lo / f) ** 8) / np.sqrt(1 + (f / hi) ** 8) * (f / lo) ** tilt
    s[0] = 0
    x = np.fft.irfft(s, n)
    return x / x.std()


def put(x, at, y, loop=False):
    """Dodaje y do x od probki `at`; w petli koncowka przechodzi na poczatek."""
    i = at + np.arange(len(y))
    if loop:
        np.add.at(x, i % len(x), y)
    else:
        ok = i < len(x)
        x[i[ok]] += y[ok]


def modes(rng, secs, base, ratios, ring, bright=0.7):
    """Uderzony kawalek stali: kilka niewspolmiernych tonow, wyzsze gasna szybciej."""
    u = t(secs)
    x = np.zeros(len(u))
    for k, r in enumerate(ratios):
        for split in (1.0, 1.0 + 0.004 * rng.random()):
            x += bright ** k * np.sin(TAU * base * r * split * u + TAU * rng.random()) * np.exp(-u * (1 + 0.6 * k) / ring)
    return x / len(ratios)


PLATE = [1.0, 1.73, 2.41, 3.13, 3.89, 5.21, 6.67, 8.3]


def hall(rng, x, secs, wet, hi=3500, loop=False):
    """Poglos: splot z gasnacym szumem."""
    tail = noise(rng, round(secs * SR), 120, hi) * np.exp(-t(secs) * 6 / secs)
    n = len(x) if loop else len(x) + len(tail)
    # W petli poglos zawija sie na poczatek.
    y = np.fft.irfft(np.fft.rfft(x, n) * np.fft.rfft(tail, n), n)[: len(x)]
    return x + wet * y / (y.std() + 1e-9) * x.std()


def wybuch(r):
    u = t(7)
    n = len(u)
    # Opadajacy ton: 85 -> 26 Hz.
    sub = np.sin(TAU * np.cumsum(26 + 59 * np.exp(-u * 3.2)) / SR) * np.exp(-u * 0.95) * (1 - np.exp(-u * 60))
    rumble = noise(r, n, 25, 130, -0.4) * (0.75 * np.exp(-u * 0.75) + 0.2 * np.exp(-((u - 1.7) / 0.6) ** 2))
    body = noise(r, n, 60, 700, -0.6) * np.exp(-u * 3.0) * 0.6
    crack = noise(r, n, 700, 9000) * np.exp(-u * 28) * 0.7
    x = 1.5 * sub + rumble * 0.55 + body + crack
    for _ in range(14):
        put(x, int(SR * (0.15 + 2.6 * r.random())), 0.28 * r.random() * modes(r, 1.2, 90 + 260 * r.random(), PLATE, 0.3))
    return np.tanh(1.6 * x) * np.minimum(1, (7 - u) / 1.2)


def pekniecie(r):
    u = t(1.5)
    x = noise(r, len(u), 900, 14000) * np.exp(-u * 170) * 1.3
    x += noise(r, len(u), 90, 500) * np.exp(-u * 45) * 0.9
    x += 1.6 * modes(r, 1.5, 610, PLATE, 0.32, 0.85)
    for at in (0.021, 0.034, 0.078):
        put(x, int(at * SR), 0.6 * noise(r, 2400, 1500, 12000) * np.exp(-t(0.05) * 260))
    return hall(r, np.tanh(x), 0.9, 0.25) * np.minimum(1, (1.5 - u) / 0.2)


def jek_stali(r):
    u = t(3.9)
    n = len(u)
    # Stal trze i puszcza: nierowne impulsy pobudzaja drgania wielkiej blachy.
    bend = 1 + 0.16 * np.sin(TAU * 0.31 * u + 0.6) + 0.05 * np.sin(TAU * 1.7 * u)
    phase = np.cumsum(74 * bend * (1 + 0.02 * np.interp(u, np.linspace(0, 3.9, 90), r.standard_normal(90)))) / SR
    grip = (phase % 1.0) ** 5 - 1 / 6 + 0.05 * noise(r, n, 200, 2500)
    f = np.fft.rfftfreq(n, 1 / SR)
    gain = 0.02 + sum(a / (1 + ((f - c) / w) ** 2) for c, w, a in [(150, 16, 1.0), (232, 14, 0.9), (347, 20, 0.8), (512, 24, 0.5), (790, 40, 0.28), (1240, 60, 0.12)])
    x = np.fft.irfft(np.fft.rfft(grip) * gain, n)
    swell = np.sin(np.pi * np.clip(u / 3.9, 0, 1)) ** 0.7 * (0.55 + 0.45 * np.sin(TAU * 0.52 * u - 0.8) ** 2)
    return hall(r, x / x.std() * swell, 1.6, 0.35, 1800) * np.minimum(1, (3.9 - u) / 0.4)


def odlamki(r):
    x = np.zeros(6 * SR)
    for _ in range(95):
        at = 4.6 * r.random() ** 1.7
        loud = (0.25 + r.random() ** 3) * (1 - at / 6.5)
        if r.random() < 0.45:
            hit = modes(r, 0.9, 180 * 2 ** (2.6 * r.random()), PLATE, 0.05 + 0.16 * r.random()) * 1.5
        else:
            d = t(0.35)
            hit = noise(r, len(d), 60, 350 + 900 * r.random()) * np.exp(-d * (18 + 30 * r.random())) * 0.7
        put(x, int(at * SR), loud * hit)
        # Kazdy kawalek odbija sie jeszcze pare razy.
        for k in range(1, r.integers(1, 4)):
            put(x, int((at + 0.16 * k * (1 - 0.12 * k)) * SR), loud * 0.35 ** k * hit)
    u = t(6)
    x += 0.09 * noise(r, len(u), 300, 4000) * np.exp(-u * 0.8)
    return np.tanh(1.8 * hall(r, x, 1.1, 0.3)) * np.minimum(1, (6 - u) / 0.8)


def wrzenie(r):
    n = 6 * SR
    x = 0.5 * noise(r, n, 45, 210, -0.3)
    for _ in range(1500):
        # Pecherz: krotki ton, ktory lekko rosnie, gdy babel sie zamyka.
        f = 75 * 2 ** (2.9 * r.random() ** 1.4)
        d = t(min(0.3, 14 / f))
        y = np.sin(TAU * f * (d + 0.9 * d * d)) * np.exp(-d * f / 4.0) * (1 - np.exp(-d * 400))
        put(x, r.integers(n), 1.3 * r.random() ** 2 * (120 / f) ** 0.35 * y, True)
    return x


def reaktor(r):
    u = t(6)
    x = np.zeros(len(u))
    # Wszystkie tony mieszcza sie w petli calkowita liczbe razy.
    for f, a in [(50, 1.0), (100, 0.55), (150, 0.16), (200, 0.1), (300, 0.04), (49.5, 0.35), (100.5, 0.2)]:
        x += a * np.sin(TAU * f * u + TAU * r.random())
    x *= 1 + 0.12 * np.sin(TAU * u / 3) + 0.06 * np.sin(TAU * u * 2 / 3 + 1)
    return x + 0.12 * noise(r, len(u), 40, 260, -0.5)


def para(r):
    u = t(5)
    n = len(u)
    x = noise(r, n, 1300, 9500, -0.15) + 0.45 * noise(r, n, 160, 900, -0.3)
    flutter = noise(r, n, 2, 14)
    return x * (1 + 0.10 * np.clip(flutter, -2.5, 2.5))


def alarm(r):
    # Dwa sygnaly buczka na petle.
    n = 4 * SR
    x = np.zeros(n)
    d = t(1.25)
    f = 415 * (1 - 0.10 * np.exp(-d * 14) - 0.05 * np.clip((d - 1.1) / 0.15, 0, 1))
    ph = TAU * np.cumsum(f) / SR
    horn = sum(np.sin(k * ph) / k ** 0.6 * np.exp(-((k * 415 - 1900) / 1300) ** 2) for k in range(1, 14))
    horn *= (1 - np.exp(-d * 60)) * np.clip((1.25 - d) / 0.07, 0, 1) * (1 + 0.18 * np.sin(TAU * 50 * d))
    for at in (0.05, 2.05):
        put(x, int(at * SR), np.tanh(1.2 * horn), True)
    return hall(r, x, 1.2, 0.22, 3000, True)


def geiger(r):
    d = t(0.45)
    x = np.sin(TAU * 2300 * d) * np.exp(-d * 900) + 0.6 * noise(r, len(d), 1200, 6000) * np.exp(-d * 1500)
    return x + 0.12 * np.sin(TAU * 820 * d) * np.exp(-d * 160)


def przycisk(r):
    x = np.zeros(round(0.6 * SR))
    # Wcisniecie i slabszy powrot.
    for at, a, f in [(0.004, 1.0, 190), (0.135, 0.45, 260)]:
        d = t(0.2)
        y = np.sin(TAU * f * d) * np.exp(-d * 55) + 0.8 * noise(r, len(d), 900, 7000) * np.exp(-d * 420) + 1.1 * modes(r, 0.2, 1150, PLATE[:5], 0.022)
        put(x, int(at * SR), a * y)
    return x


# nazwa: (funkcja, sredni albo szczytowy poziom). Petle rowna sie srednia, reszte szczytem.
SOUNDS = {
    "wybuch": (wybuch, 0.95), "pekniecie": (pekniecie, 0.75), "jek_stali": (jek_stali, 0.75), "odlamki": (odlamki, 0.95),
    "geiger": (geiger, 0.8), "przycisk": (przycisk, 0.54),
    "wrzenie": (wrzenie, -0.136), "reaktor": (reaktor, -0.10), "para": (para, -0.28), "alarm": (alarm, -0.20),
}

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    for n, (name, (make, level)) in enumerate(SOUNDS.items()):
        x = make(np.random.default_rng(1986 + n))
        x = x * (level / abs(x).max() if level > 0 else -level / x.std())
        assert np.isfinite(x).all() and abs(x).max() < 1.45, name
        pcm = (np.clip(x, -0.99, 0.99) * 32767).astype("<i2").tobytes()
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", str(SR), "-ac", "1", "-i", "-", "-c:a", "libvorbis", "-q:a", "5",
                        "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact", os.path.join(OUT, name + ".ogg")], input=pcm, check=True)
        print(f"{name}: {len(x) / SR:.2f} s, szczyt {abs(x).max():.2f}")
