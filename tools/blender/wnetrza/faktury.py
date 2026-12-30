# Faktury wnetrz: arkusze szare z czterema polami (jasnosc, chropowatosc, nachylenie w obu kierunkach), jak w tools/swiat/materialy.py.
#   python -I faktury.py pobrane web/vr/wnetrza/faktury [detal]     `detal` liczy sam ostatni arkusz
# Czesc jest ze zdjec CC0 z polyhaven.com (skrypt sam je pobiera do `pobrane`), reszta jest policzona.
import sys, site, os, json, urllib.request; sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image
src, out = sys.argv[1:3]; os.makedirs(out, exist_ok=True); R = np.random.default_rng(7); N = 1024
def get(u): return urllib.request.urlopen(urllib.request.Request(u, headers={'User-Agent': 'asset-fetch/1.0'}), timeout=120).read()
def photo(t):
    d = f'{src}/tex/{t}'; os.makedirs(d, exist_ok=True)
    if not os.path.exists(f'{d}/ok'):
        f = json.loads(get('https://api.polyhaven.com/files/' + t))
        for k in ('Diffuse', 'nor_gl', 'Rough'): q = f[k]['1k']; open(f'{d}/{k}.jpg', 'wb').write(get((q.get('jpg') or q['png'])['url']))
        open(f'{d}/ok', 'w').close()
    im = lambda k, m: np.asarray(Image.open(f'{d}/{k}.jpg').convert(m).resize((N, N), Image.LANCZOS), np.float32) / 255
    c = im('Diffuse', 'RGB'); c = np.where(c < .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4) @ np.array([.2126, .7152, .0722]); n = im('nor_gl', 'RGB') * 2 - 1
    return c / c.mean(), im('Rough', 'L'), n[..., 0] / np.maximum(n[..., 2], .3), n[..., 1] / np.maximum(n[..., 2], .3)
fx, fy = np.meshgrid(np.fft.fftfreq(N) * N, np.fft.fftfreq(N) * N); K = np.hypot(fx, fy)
def szum(lo, hi, sx=1, sy=1, s=1.0):
    'Szum, ktory zszywa sie na brzegach: fale od `lo` do `hi` na obrazek, rozciagniety sx, sy razy.'
    k = np.hypot(fx * sx, fy * sy); f = np.fft.fft2(R.normal(size=(N, N))) * np.exp(-(k / hi) ** 2) * (1 - np.exp(-(k / lo) ** 2)) * np.maximum(k, 1) ** -s; a = np.fft.ifft2(f).real; return (a - a.mean()) / a.std()
def flat(c, k0, ile): low = np.fft.ifft2(np.fft.fft2(c) * np.exp(-(K / k0) ** 2)).real; return c - (low - c.mean()) * ile
def spad(h, bok): # wysokosc w metrach na nachylenie; `bok` to rozmiar kafla
    d = bok / N; return (np.roll(h, 1, 1) - np.roll(h, -1, 1)) / (2 * d), (np.roll(h, -1, 0) - np.roll(h, 1, 0)) / (2 * d)
def zapisz(o, c, r, gx, gy, q=80):
    A = [np.clip(c * .5, 0, 1), np.clip(r, 0, 1), np.clip(.5 + gx / 2.4, 0, 1), np.clip(.5 + gy / 2.4, 0, 1)]
    Image.fromarray((np.block([[A[0], A[1]], [A[2], A[3]]]) * 255 + .5).astype(np.uint8)).save(f'{out}/{o}.webp', quality=q, method=6); print(o, os.path.getsize(f'{out}/{o}.webp') // 1024, 'kB; jasnosc', c.mean().round(2), 'nachylenie', np.abs(gx).mean().round(3))
Y, X = np.mgrid[0:N, 0:N] / N
def rysy(n, dl, sila, kat=None): # cienkie zadrapania
    a = np.zeros((N, N), np.float32)
    for _ in range(n):
        x, y, t, l = R.random() * N, R.random() * N, (R.random() * np.pi if kat is None else kat + R.normal() * .12), dl * R.random() * N; s = np.arange(0, l, .7); b = R.normal() * .002; X_ = (x + np.cos(t + b * s) * s).astype(int) % N; Y_ = (y + np.sin(t + b * s) * s).astype(int) % N; a[Y_, X_] = np.maximum(a[Y_, X_], sila * (.3 + .7 * R.random()))
    return a
def dziurki(n, r0, r1, glad=1.0): # drobne pory: `n` dolkow o promieniu r0..r1 pikseli, 0..1
    a = np.zeros((N, N), np.float32); q = np.arange(-int(r1 * 2) - 2, int(r1 * 2) + 3); dx, dy = np.meshgrid(q, q)
    for _ in range(n): x, y, r, e, t = R.integers(N), R.integers(N), r0 + (r1 - r0) * R.random() ** 3, .6 + .8 * R.random(), R.random() * 3.1; u, v = dx * np.cos(t) + dy * np.sin(t), (dy * np.cos(t) - dx * np.sin(t)) / e; ix, iy = np.ix_((y + q) % N, (x + q) % N); a[ix, iy] = np.maximum(a[ix, iy], np.clip((r + glad - np.hypot(u, v)) / glad, 0, 1) * (.4 + .6 * R.random()))
    return a
def detal(): # 15: to, co widac dopiero z pol metra, kafel 0,5 m. Pola: farba z walka, beton z porami, nachylenie w obu kierunkach.
    global R; R = np.random.default_rng(15); w = szum(45, 130, s=.2); f = szum(150, 420, s=.1); p1, p2, p3 = dziurki(420, .5, 2.2), dziurki(2600, .4, 1.6), dziurki(170, 2, 7, 2); r = rysy(110, .10, 1); pek = np.clip(1 - np.abs(szum(2, 40, s=1.2)) * 60, 0, 1) * (szum(1, 6) > .9)
    farba = .5 + .016 * w + .014 * f + .010 * szum(6, 30) - .15 * p1 - .035 * r; beton = .5 + .034 * f + .020 * szum(30, 110, s=.3) + .014 * szum(3, 12) - .20 * p2 - .26 * p3 - .12 * pek
    gx, gy = spad(w * 3.6e-5 - p1 * 1.5e-4 - p3 * 2.5e-4 + f * 6e-6, .5); a = [np.clip(q, 0, 1) for q in (farba, beton, .5 + gx / 2.4, .5 + gy / 2.4)]
    Image.fromarray((np.block([[a[0], a[1]], [a[2], a[3]]]) * 255 + .5).astype(np.uint8)).save(f'{out}/detal.webp', quality=82, method=6); print('detal', os.path.getsize(f'{out}/detal.webp') // 1024, 'kB; odchylenie', farba.std().round(3), beton.std().round(3), 'nachylenie', np.abs(gx).mean().round(3))
if sys.argv[3:] == ['detal']: detal(); sys.exit()
# 0: farba na blasze: lekkie fale, skorka pomaranczy, rysy, przetarcia. 1 m.
s = rysy(150, .16, 1); h = szum(60, 220, s=.6) * 3e-5 + szum(2, 9) * 1.6e-4 - s * 4e-5; pl = szum(2, 14); gx, gy = spad(h, 1.0)
zapisz('gladki', 1 + .035 * szum(1, 7) + .02 * szum(60, 300, s=.4) + s * .10 - np.clip(pl - 1.7, 0, 1) * .12, .5 + .05 * szum(2, 20) + .10 * s + .10 * np.clip(szum(3, 12) - .8, 0, 2), gx, gy, 78)
# 1: malowana sciana i 4: posadzka z zywicy, ze zdjec
c, r, gx, gy = photo('painted_concrete_02'); zapisz('tynk', 1 + (flat(c, 6, .95) - 1) * .22 + .02 * szum(2, 8), .5 + (r - r.mean()) * .5, gx * .8, gy * .8, 80)
c, r, gx, gy = photo('smooth_concrete_floor'); zapisz('zywica', 1 + (flat(c, 3, .85) - 1) * .22 + rysy(160, .3, .10), .5 + (r - r.mean()) * .9 + rysy(200, .25, .16), gx * .5, gy * .5, 78)
# 3: posadzka z plytek 150 mm. Kafel ma 1,2 m.
def kafle(n, fuga, faza): # maska fugi, numer plytki i wysokosc
    u, v = X * n, Y * n; e = np.minimum(np.minimum(u % 1, 1 - u % 1), np.minimum(v % 1, 1 - v % 1)); return np.clip((e - fuga) / faza, 0, 1), (v.astype(int) % n) * n + u.astype(int) % n
m, i = kafle(8, .010, .02); t = R.normal(size=64)[i]; tx, ty = R.normal(size=64)[i] * .006, R.normal(size=64)[i] * .006
gx, gy = spad(m * 9e-4 + szum(20, 120) * 1.5e-5, 1.2); zapisz('plytki', np.where(m > .5, 1 + .055 * t + (szum(3, 40) * .035 + szum(40, 300, s=.4) * .03), .50 + .06 * szum(4, 60)) - np.clip(szum(2, 10) - 1.2, 0, 1) * .12, np.where(m > .5, .5 + .05 * szum(2, 18) + .03 * t, .95), gx + tx, gy + ty, 80)
# 11: glazura 150 mm. Kafel ma 0,9 m.
m, i = kafle(6, .009, .03); t = R.normal(size=36)[i]; gx, gy = spad(m * 8e-4 + szum(3, 12) * 4e-5, .9); zapisz('glazura', np.where(m > .4, 1 + .02 * t + .012 * szum(2, 20), .62 + .08 * szum(3, 40)), np.where(m > .4, .5 + .03 * szum(2, 14), .98), gx + R.normal(size=36)[i] * .008, gy + R.normal(size=36)[i] * .008, 80)
# 5: blacha ryflowana, 0,5 m
c, r, gx, gy = photo('metal_plate'); zapisz('ryfel', np.clip(1 + (flat(c, 2, .8) - 1) * .55, .3, 1.8), .5 + (r - r.mean()) * .8, gx, gy, 80)
# 6: stal szczotkowana, 0,6 m
b = szum(1, 420, 1 / 60, 1, .25); gx, gy = spad(b * 4e-6 + szum(1, 5) * 1e-4, .6); zapisz('szczotka', 1 + .05 * b + .03 * szum(1, 6) + rysy(60, .2, .08), .5 + .07 * b + .05 * szum(2, 12) + rysy(80, .2, .15), gx, gy, 74)
# 7: oslona izolacji z cienkiej blachy: wgniecenia i smugi, 1,2 m
w = np.zeros((N, N))
for _ in range(26): x, y, q, a = R.random(), R.random(), .02 + .07 * R.random() ** 2, R.random(); dx = (X - x + .5) % 1 - .5; dy = (Y - y + .5) % 1 - .5; w -= a * q * np.exp(-((dx * (1 + R.random())) ** 2 + dy ** 2) / (.35 * q * q)) * .06
gx, gy = spad(w + szum(1, 6) * 9e-4 + szum(8, 40) * 5e-5, 1.2); zapisz('oslona', 1 + .05 * szum(1, 12) + .03 * szum(30, 300, s=.4) + rysy(120, .12, .10), .5 + .07 * szum(2, 30) + rysy(140, .14, .16), gx, gy, 78)
# 8: odlew pod grubym lakierem, 0,8 m
gx, gy = spad(szum(30, 200, s=.8) * 1.1e-4 + szum(3, 14) * 4e-4, .8); zapisz('odlew', 1 + .008 * szum(2, 12) + .018 * szum(60, 400, s=.3) + rysy(40, .1, .06), .5 + .05 * szum(2, 40), gx, gy, 76)
# 9: blacha trapezowa: szesc fal na 1,2 m
u = X * 6 % 1; p = np.clip(np.minimum(u - .08, .62 - u) / .09, 0, 1); gx, gy = spad(p * .022, 1.2); zapisz('trapez', 1 - .10 * (1 - p) + .04 * szum(1, 10) + .03 * szum(1, 60, 1, .1), .5 + .06 * szum(2, 30), np.clip(gx, -1.1, 1.1), gy + szum(2, 6) * .004, 80)
# 10: linoleum, 2 m
c, r, gx, gy = photo('linoleum_brown'); zapisz('lino', 1 + (flat(c, 3, .9) - 1) * .7 + rysy(200, .15, .07), .5 + (r - r.mean()) + .06 * szum(1, 9) + rysy(200, .15, .12), gx * .7, gy * .7, 78)
# 12: wiazka kabli w korycie, 0,6 m: kable biegna w gore obrazka
n = 14; u = X * n + .22 * np.sin(2 * np.pi * (Y + R.random(n)[(X * n).astype(int) % n])) ; i = np.floor(u).astype(int) % n; q = u % 1 - .5; h = np.sqrt(np.clip(.25 - q * q, 0, 1)) * .042; gx, gy = spad(h, .6); zapisz('kable', (.55 + .9 * R.random(n)[i]) * (.35 + 1.3 * np.sqrt(np.clip(.25 - q * q, 0, 1))), np.full((N, N), .5) + .05 * szum(4, 60), np.clip(gx, -1.1, 1.1), np.clip(gy, -1.1, 1.1), 78)
# 13: krata pomostowa: plaskowniki co 40 mm i prety co 100 mm, kafel 0,4 m. Drugie pole to przezroczystosc.
a = np.minimum(X * 10 % 1, 1 - X * 10 % 1) < .055; b = np.minimum(Y * 4 % 1, 1 - Y * 4 % 1) < .03; zapisz('krata', np.where(a, 1.05, .8) + .06 * szum(4, 100), (a | b) * 1.0, np.where(a, np.sign(X * 10 % 1 - .5) * -.25, 0), np.where(b & ~a, .3, 0), 84)
# 14: brud: zacieki w dol, plamy, kurz i drobne przetarcia, kafel 6 m
z = np.clip(szum(2, 160, 1, 1 / 14, .7) * .5 + szum(1, 12) * .5, -3, 3); Image.fromarray((np.block([[np.clip(.5 + .22 * z, 0, 1), np.clip(.5 + .2 * szum(1, 60, s=1.3), 0, 1)], [np.clip(.5 + .2 * szum(2, 500, s=1.0), 0, 1), np.clip(.5 + .2 * szum(1, 9), 0, 1)]]) * 255).astype(np.uint8)).save(f'{out}/brud.webp', quality=74, method=6); print('brud', os.path.getsize(f'{out}/brud.webp') // 1024, 'kB')
detal()
