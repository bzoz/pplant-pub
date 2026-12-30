"""Faktury sterowni w jednym slupku 512 x 5120: python faktury.py katalog_pobranych web/vr/sterownia/faktury.webp

Zdjecia CC0 z polyhaven.com pobiera ten sam skrypt z opcja `--pobierz katalog`. Kolejnosc warstw musi sie zgadzac z LAYER w web/vr/sterownia/bryla.js."""
import sys, os, json, urllib.request
import numpy as np
from PIL import Image, ImageFilter
N = 512
PHOTOS = ['granite_tile_03', 'terrazzo_tiles', 'sapele_veneer', 'dirty_carpet', 'linoleum_brown']
def get(u): return urllib.request.urlopen(urllib.request.Request(u, headers={'User-Agent': 'asset-fetch/1.0'}), timeout=60).read()
if sys.argv[1] == '--pobierz':
    os.makedirs(sys.argv[2], exist_ok=True)
    for t in PHOTOS:
        q = json.loads(get('https://api.polyhaven.com/files/' + t))['Diffuse']['1k']; open(f'{sys.argv[2]}/{t}-Diffuse.jpg', 'wb').write(get(q['jpg']['url']))
    sys.exit()
src, out = sys.argv[1:3]; rng = np.random.default_rng(7)
def photo(t, n=N): return np.asarray(Image.open(f'{src}/{t}-Diffuse.jpg').convert('RGB').resize((n, n), Image.LANCZOS)).astype(float) / 255
def noise(cells, seed=None):
    """Gladki szum, ktory sam do siebie pasuje na brzegach."""
    r = np.random.default_rng(seed) if seed is not None else rng; f = np.fft.fftfreq(N) * N; k = np.hypot(*np.meshgrid(f, f)); s = np.fft.fft2(r.standard_normal((N, N))) * np.exp(-((k - cells) / (0.45 * cells + 1)) ** 2); a = np.real(np.fft.ifft2(s)); return a / a.std()
def grey(a): return np.repeat(a[..., None], 3, 2)
def flat(c, target, gain=1.0):
    """Wyrownuje zdjecie do zadanej sredniej, zeby barwe nadawala farba."""
    m = c.mean((0, 1)); return np.clip(target + (c - m) * gain, 0, 1)
def paint():
    a = 0.80 + 0.010 * noise(90) + 0.007 * noise(180) + 0.012 * noise(5) + 0.010 * noise(16)
    # Rysy i starte miejsca.
    im = Image.new('L', (N, N), 0); from PIL import ImageDraw; d = ImageDraw.Draw(im)
    for _ in range(26):
        x, y = rng.integers(20, N - 20, 2); t = rng.uniform(0, 6.28); l = rng.uniform(8, 46); d.line([x, y, min(N - 3, max(3, x + l * np.cos(t))), min(N - 3, max(3, y + l * np.sin(t)))], fill=int(rng.uniform(50, 150)))
    s = np.asarray(im.filter(ImageFilter.GaussianBlur(0.6))) / 255; return grey(np.clip(a - 0.10 * s, 0, 1))
def ceiling():
    a = 0.86 + 0.012 * noise(40) + 0.008 * noise(120); h = noise(70, 3) + 0.5 * noise(30, 4); a -= 0.16 * np.clip(h - 1.25, 0, 1); p = noise(150, 5); a -= 0.10 * np.clip(p - 2.0, 0, 1)
    e = np.minimum(np.arange(N), N - 1 - np.arange(N)); m = np.minimum(e[:, None], e[None, :]); bar = m < 10; a[bar] = 0.93; a[(m >= 10) & (m < 13)] = 0.42; a[m < 1] = 0.80; return grey(np.clip(a, 0, 1))
def hide():
    # Skora i tloczone tworzywo: komorki Woronoja, brzegi ciemniejsze.
    q = rng.uniform(0, N, (2600, 2)); from itertools import product
    best = np.full((N, N), 1e9); second = best.copy(); cell = 16; grid = {}
    for p in q: grid.setdefault((int(p[0]) // cell, int(p[1]) // cell), []).append(p)
    G = N // cell; Y, X = np.mgrid[0:N, 0:N]
    for (cx, cy), ps in grid.items():
        for p in ps:
            x0, y0 = int(p[0]) - 22, int(p[1]) - 22; xs, ys = np.arange(x0, x0 + 45), np.arange(y0, y0 + 45); d = np.hypot(xs[None, :] - p[0], ys[:, None] - p[1]); I = np.ix_(ys % N, xs % N); b, s = best[I], second[I]; n1 = np.minimum(b, d); n2 = np.where(d < b, b, np.minimum(s, d)); best[I], second[I] = n1, n2
    edge = np.clip((second - best) / 3.2, 0, 1); return grey(np.clip(0.62 + 0.20 * edge + 0.02 * noise(6), 0, 1))
def steel():
    r = rng.standard_normal((N, N)); f = np.fft.fftfreq(N) * N; kx, ky = np.meshgrid(f, f); s = np.fft.fft2(r) * np.exp(-(kx / 5) ** 2 - (ky / 150) ** 2); a = np.real(np.fft.ifft2(s)); a /= a.std(); return grey(np.clip(0.74 + 0.045 * a + 0.02 * noise(4), 0, 1))
def raised():
    a = 0.80 + 0.015 * noise(120) + 0.012 * noise(200) + 0.012 * noise(5); a -= 0.10 * np.clip(noise(90, 9) - 1.6, 0, 1); e = np.minimum(np.arange(N), N - 1 - np.arange(N)); m = np.minimum(e[:, None], e[None, :]); a[m < 3] = 0.10; a[(m >= 3) & (m < 5)] = 0.9; return grey(np.clip(a, 0, 1))
def carpet():
    c = photo('dirty_carpet').mean(2); c = np.roll(c, N // 4, 0); c = c - np.asarray(Image.fromarray((c * 255).astype('uint8')).filter(ImageFilter.GaussianBlur(7))) / 255; return grey(np.clip(0.55 + 1.7 * c + 0.006 * noise(9), 0, 1))
def lino():
    a = photo('linoleum_brown').mean(2); a = a - a.mean(); a = 0.80 + 0.6 * a + 0.03 * noise(12) + 0.03 * noise(28); e = np.minimum(np.arange(N), N - 1 - np.arange(N)); m = np.minimum(e[:, None], e[None, :]); a[m < 1.5] -= 0.22; return grey(np.clip(a, 0, 1))
granite = photo('granite_tile_03'); granite = np.clip(granite * np.array([0.98, 1.02, 1.08]) * 0.86, 0, 1)
wood = photo('sapele_veneer'); wood = np.rot90(np.clip(((wood - wood.mean((0, 1))) * 1.25 + wood.mean((0, 1))) * np.array([0.74, 0.66, 0.56]), 0, 1))
wood = np.rot90(wood, -1)
L = [paint(), granite, photo('terrazzo_tiles'), wood, ceiling(), hide(), carpet(), steel(), lino(), raised()]
im = Image.fromarray((np.concatenate(L) * 255 + 0.5).astype('uint8')); im.save(out, quality=82, method=6); print(out, im.size, os.path.getsize(out) // 1024, 'KB', [tuple(np.round(l.mean((0, 1)), 3)) for l in L])
if len(sys.argv) > 3:
    s = Image.new('RGB', (5 * 512, 1024)); [s.paste(Image.fromarray((l * 255).astype('uint8')), ((k % 5) * 512, k // 5 * 512)) for k, l in enumerate(L)]; s.save(sys.argv[3])
