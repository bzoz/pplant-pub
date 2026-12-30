# Teren wokol elektrowni dla widoku 3D: barwa z lotu ptaka i wysokosci, las oraz woda. python mapa.py ../../web/vr/swiat
# Uklad jak na stronie: metry, elektrownia w srodku, z rosnie do przodu. Droge i rzeke zna tez `web/vr/world.js`.
import sys
import numpy as np
from PIL import Image
out = sys.argv[1]
R, N = 3000.0, 2048
rng = np.random.default_rng(7)
s = (np.arange(N) + .5) / N * 2 * R - R
X, Z = np.meshgrid(s, s)
r = np.hypot(X, Z)
step = lambda a, b, v: (lambda t: t * t * (3 - 2 * t))(np.clip((v - a) / (b - a), 0, 1))

def noise(size, seed):
    n = int(np.ceil(2 * R / size)) + 3
    g = np.random.default_rng(seed).random((n, n))
    u, v = (X + R) / size, (Z + R) / size
    i, j = u.astype(int), v.astype(int)
    f, h = u - i, v - j
    f, h = f * f * (3 - 2 * f), h * h * (3 - 2 * h)
    return (g[j, i] * (1 - f) + g[j, i + 1] * f) * (1 - h) + (g[j + 1, i] * (1 - f) + g[j + 1, i + 1] * f) * h
def fbm(size, seed, n=4): return sum(noise(size / 2 ** k, seed + k) * .5 ** k for k in range(n)) / sum(.5 ** k for k in range(n))

river = -430 + 95 * np.sin(X / 610 + .6) + 45 * np.sin(X / 233) - 120 * step(900, 2600, np.abs(X))
road = 96 + step(170, 900, np.abs(X)) * (110 * np.sin(X / 720) + 40 * np.sin(X / 310))
dr, width = np.abs(Z - river), 44 + 14 * np.sin(X / 380)
water = dr < width

# Wysokosc: przy elektrowni plasko, dalej lagodne pagorki, nad rzeka niska skarpa, na horyzoncie wzgorza.
hills = (fbm(1500, 11) - .42) * 95 * step(250, 1500, r) + 45 * step(1900, 3000, r) * fbm(1100, 21)
bank = step(width - 6, width + 90, dr)
H = hills * bank * step(0, 60, np.abs(Z - road)) ** .5 - 6.5 * (1 - bank) * step(150, 260, r)
H = H * step(150, 330, r)

# Las: od tylu i z boku podchodzi blisko plotu, z przodu zostaje otwarty widok na laki.
f = fbm(520, 31) - .03 + .07 * step(-60, -240, Z) - .15 * step(-20, 160, Z) * step(900, 300, r) + .04 * step(100, 700, X)
# Nadrzeczna laka za elektrownia: z drona widac stad rzeke.
f = f - .16 * step(120, 40, np.abs(X - 60 + .35 * (Z + 60))) * step(-40, -90, Z) * step(river - 30, river + 40, Z)
line = np.abs((X - 24) * .866 + (Z + 66) * .5) < 24            # przecinka pod linia wysokiego napiecia
line &= Z < -60
wood = step(.505, .535, f) * (dr > width + 9) * (np.abs(Z - road) > 13) * ~line
clear = np.maximum(np.maximum(np.abs(X) - 78, -Z - 64), Z - 88)   # teren zakladu
wood *= step(6, 22, clear + 9 * (noise(18, 5) - .5))
wood = np.maximum(wood, (step(6, 14, clear) * (fbm(90, 77, 2) > .66) * (dr > width + 8) * (np.abs(Z - road) > 12) * ~line) * .55)

# Pola: pasy obrocone o kilkanascie stopni, kazdy z wlasna uprawa i sladami maszyn.
a = np.radians(17)
U, V = X * np.cos(a) + Z * np.sin(a), -X * np.sin(a) + Z * np.cos(a)
row = np.floor(V / 330 + 40).astype(int)
wide = np.random.default_rng(3).uniform(70, 170, 200)[row % 200]
col = np.floor(U / wide + 100).astype(int)
pick = np.random.default_rng(9).random((400, 400))[row % 400, col % 400]
shade = np.random.default_rng(10).uniform(.86, 1.12, (400, 400))[row % 400, col % 400]
crops = np.array([[96, 112, 52], [120, 124, 62], [80, 100, 46], [148, 136, 78], [128, 104, 74], [112, 116, 58], [172, 160, 44]], float)
k = np.digitize(pick, [.24, .46, .62, .78, .88, .97])
field = crops[k] * shade[..., None] * (1 + .05 * np.sin(U / 3.1 * 2 * np.pi / 4))[..., None]
edge = np.minimum(np.abs((U / wide + 100) % 1 - .5), .5) ; border = (np.abs(edge - .5) * wide < 2.4) | (np.abs(((V / 330 + 40) % 1) - .5) > .491)
is_field = step(.47, .455, f) * step(260, 420, r) * (dr > width + 40) * (np.abs(Z - road) > 9)
meadow = np.array([98, 106, 58.]) * (1 + .34 * (fbm(140, 41) - .5) + .16 * (noise(7, 43) - .5))[..., None] + (fbm(320, 47) - .5)[..., None] * np.array([46, 20, 6.])
C = meadow * (1 - is_field[..., None]) + field * is_field[..., None]
C[border & (is_field > .5)] = [84, 92, 50]
shore = step(width + 26, width + 3, dr); C = C * (1 - shore[..., None] * .55) + np.array([124, 116, 84.]) * shore[..., None] * .55
floor = np.array([50, 56, 32.]) * (1 + .3 * (noise(11, 51) - .5))[..., None]
C = C * (1 - wood[..., None]) + floor * wood[..., None]
far = np.array([36, 47, 25.]) * (1 + .5 * (noise(13, 53) - .5) + .35 * (noise(5.9, 57) - .5))[..., None]     # z daleka widac korony, nie sciolke
t = (wood * step(700, 1000, r))[..., None]; C = C * (1 - t) + far * t
C[water] = [40, 52, 48]
tar = np.abs(Z - road) < 3.6; C[tar & (r > 140)] = [92, 92, 90]
Image.fromarray(np.clip(C, 0, 255).astype(np.uint8)).save(f'{out}/mapa.webp', quality=80, method=6)

# Dane: R wysokosc (-10..90 m), G las, B woda; co cztery piksele.
m = 4; q = lambda A: A.reshape(N // m, m, N // m, m).mean((1, 3))
D = np.dstack([np.clip((q(H) + 10) / 100, 0, 1), q(wood.astype(float)), q(water.astype(float))])
Image.fromarray((D * 255 + .5).astype(np.uint8)).save(f'{out}/mapa-d.webp', lossless=True, method=6)
print('wysokosci', H.min().round(1), H.max().round(1), 'las', wood.mean().round(3))
if len(sys.argv) > 2: Image.fromarray(np.clip(C, 0, 255).astype(np.uint8)).resize((1000, 1000)).save(sys.argv[2])
