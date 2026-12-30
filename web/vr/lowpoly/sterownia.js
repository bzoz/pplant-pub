// Sterownia w stylu low-poly: sciany, tablice, podloga i meble maja plaskie scianki i farby z rysunku 2D. Przyrzady, pismo, cyfry i ekrany
// zostaja gladkie, bo maja byc czytelne; dostaja tylko to samo cieple swiatlo co reszta sali.
import { WSPOLNE_SALI, PLASKA, zmien } from './cienie.js';
import { kolumny, wybierz } from './boki.js';

/** Barwa swiatla jak w halach: cien chlodny, plama pod lampa ciepla. */
const NASTROJ = /* glsl */`vec3 nastroj(vec3 L) { float j = dot(L, vec3(.3, .5, .2)) * 1.9; return L * mix(vec3(.89, .98, 1.02), vec3(1.07, 1.01, .89), smoothstep(.30, 1.5, j)) * min(1.55 * pow(max(j, .001), -.25), 2.8); }`;

/** Farby scian i mebli: [bylo, jest]. Tablice zostaja jasniejsze od lamperii, zeby czarne napisy nie zginely. */
const BARWY = {
  0x8aa891: 0x7a9a85, 0x7d9a85: 0x2f6452, 0x7a4a30: 0x8f5429, 0x1b1f22: 0x1a2124, 0xc9bfa6: 0xaca38c, 0xd0c8b4: 0xaca38c, 0xc6bfab: 0xb0a88f, 0x66727e: 0x586a7a, 0xd2d0c6: 0xa09c8b, 0xb9b2a0: 0x9f9680, 0x8f958f: 0x7a857f, 0x7f867f: 0x67746e, 0x6b7276: 0x434e54, 0xd9dcdc: 0x7a858a, 0x9a9e9f: 0x5b666b,
};
export function przemaluj(g) {
  const c = g.attributes.aCoat.array, m = g.attributes.aKind.array; for (let i = 0; i < c.length; i += 4) {
    if (m[i + 3] >= 16) continue; const h = (c[i] << 16) + (c[i + 1] << 8) + c[i + 2], q = BARWY[h]; if (q !== undefined) { c[i] = q >> 16; c[i + 1] = q >> 8 & 255; c[i + 2] = q & 255; continue; }
    const [r, G, b] = [c[i], c[i + 1], c[i + 2]], l = 0.3 * r + 0.55 * G + 0.15 * b, k = l > 170 ? 0.84 : 0.92; for (const [j, v] of [[0, r], [1, G], [2, b]]) c[i + j] = Math.round((l + (v - l) * 0.92) * k);
  } return g;
}

const cel = r => r < 0.05 ? 6 : r < 0.14 ? 8 : r < 0.4 ? 10 : 14;
/** Forma sali robi okragle rzeczy z kilku scianek. Wierzcholki zostaja te same, zmienia sie tylko to, ktore z nich lacza trojkaty, wiec mapa swiatla dalej pasuje. */
export function nastaw(m) {
  const { patch, lathe, tube } = m; let boki = 0, wiersze = null;
  m.patch = function (nu, nv, f, coat, w, h, o = {}) {
    const t = this.i.length, a = this.count, c = patch.call(this, nu, nv, f, coat, w, h, o), C = boki && nu > boki ? kolumny(nu, boki) : null, W = wiersze?.at(-1) === nv ? wiersze : null; if (!C && !W) return c;
    const X = C ?? Array.from({ length: nu + 1 }, (_, i) => i), Y = W ?? Array.from({ length: nv + 1 }, (_, i) => i), at = (j, i) => a + Y[j] * (nu + 1) + X[i]; this.i.length = t;
    for (let j = 0; j + 1 < Y.length; j++) for (let i = 0; i + 1 < X.length; i++) { const [q, p, r, s] = [at(j, i), at(j, i + 1), at(j + 1, i), at(j + 1, i + 1)]; if (o.flip) this.i.push(q, r, p, p, r, s); else this.i.push(q, p, r, p, s, r); } return c;
  };
  const z = (n, l, f) => { [boki, wiersze] = [n, l]; try { return f(); } finally { [boki, wiersze] = [0, null]; } };
  m.lathe = function (place, profile, ...a) { return z(cel(Math.max(...profile.map(p => p[0]))), null, () => lathe.call(this, place, profile, ...a)); };
  m.tube = function (pts, r, ...a) { return z(cel(r), pts.length > 3 ? wybierz(pts, 31) : null, () => tube.call(this, pts, r, ...a)); }; return m;
}

/** Sciany, pulpity, meble. */
export function sala(ROOM) {
  const f = ROOM.fragment, i = f.indexOf('void main() {'), koniec = f.slice(f.indexOf('\n#include <tonemapping_fragment>'));
  return { vertex: ROOM.vertex, fragment: f.slice(0, i) + WSPOLNE_SALI + PLASKA + NASTROJ + /* glsl */`
const float BOK[10] = float[10](.6, 1.5, 1.6, 1.1, .6, .16, 1., .3, .305, .6);
float scianka(vec3 n, vec3 g) { const vec3 k = vec3(.24, .90, .36); vec3 a = abs(n); float w = mix(.50, .12, step(.999, max(a.x, max(a.y, a.z)))), d = dot(n, vec3(-.64, .42, .64)); return clamp((.72 + .46 * dot(n, k)) / max(.72 + .46 * dot(g, k), .30), .5, 1.6) * (1. + w * max(d, .55 * d)) * (1. + .22 * w * sin(dot(n, vec3(11., 6., 14.)))); }
float przygas(float m) { return m < .42 ? 1. : (.42 + .43 * (1. - exp((.42 - m) / .43))) / m; }
vec3 zywo(vec3 c) { return max(mix(vec3(dot(c, vec3(.3, .55, .15))), c, 1.22), 0.); }
float plam(vec2 c) { return kprog((knoise(c * .5) * .6 + knoise(c * 1.2 + 40.) * .4) * 5. + .5) / 5.; }
void main() {
  int k = int(vK.x + .5); vec3 G = normalize(vN), N = plasko(-vV), col = lin(vC.rgb), V = normalize(vV), a = abs(G); if (any(isnan(N))) N = G; if (dot(G, N) < 0.) G = -G; float glow = floor(vK.w / 16. + .01), metal = vK.y / 255., rough = vC.a;
  // Prosta sciana ma farbe w metrach sali, a to, co krzywe albo pochyle, po wlasnej fakturze.
  bool prosto = max(a.x, max(a.y, a.z)) > .99; int os = a.y > a.x && a.y > a.z ? 1 : a.x > a.z ? 0 : 2; vec2 u = vUv * BOK[k], c = prosto ? os == 0 ? vP.zy : os == 1 ? vP.xz : vP.xy : u; float s = kbok(fwidth(u), .002), p = plam(c), z = smoothstep(.10, .03, s);
  if (glow > .5) { // Klosz lampy: raster jak w oprawie.
    vec2 r = fract(u / .15); vec3 b = lin(vC.rgb) * mix(1., min(r.x, r.y) < .12 ? .82 : 1., z); gl_FragColor = vec4(b * (glow < 1.5 ? uMain * vec3(2.6, 2.3, 1.75) + .02 : glow < 2.5 ? uSpare * 3.5 + .05 : vec3(1.6)) * uGain + (glow < 2.5 && glow > 1.5 ? b * lamps(vL) * .8 * uGain : vec3(0.)), 1.);
  } else {
    if (k == 6) { vec2 g = floor(u / .5); col *= mix(1., mod(g.x + g.y, 2.) < .5 ? 1.08 : .88, smoothstep(.25, .08, s)) * (.80 + .34 * p); rough = .95; }
    else if (k == 4 || k == 9) { vec2 g = mod(u, .6); col *= .82 + .34 * p; if (min(g.x, g.y) < max(.012, s)) col *= mix(1., .66, z); }
    else if (k == 8) { vec2 g = floor(u / .61), r = u - g * .61; col *= mix(1., mod(g.x + g.y, 2.) < .5 ? 1.07 : .87, smoothstep(.25, .08, s)) * (.82 + .34 * p); }
    else if (k == 1 || k == 2) { vec2 g = mod(u, .8); col *= (.80 + .30 * p) * (.90 + .20 * kprog(knoise(c * 7.) * 3. + .5) / 3.); if (min(g.x, g.y) < max(.012, s)) col *= mix(1., .68, z); }
    else if (k == 3) { col *= .76 + .40 * kprog(knoise(vec2(u.x * 1.1, u.y * 13.)) * 4. + .5) / 4.; }
    else { col *= .82 + .32 * p; if (metal > .5) metal = .55; }
    col = zywo(col); vec3 L = nastroj(lamps(vL)) * scianka(N, G), m = col * L; L *= przygas(max(m.r, max(m.g, m.b))); rough = max(rough, .32); gl_FragColor = vec4((col * (1. - metal) * L + gloss(vP, V, N, mix(vec3(.04), col, metal), rough, L)) * uGain, 1.);
  }` + koniec };
}
/** Przyrzady zostaja gladkie i dostaja swiatlo w tej samej barwie. Podswietlone klawisze swieca slabiej, bo poswiata obrazu zalalaby napis. */
export const przyrzady = FLEET => ({ vertex: FLEET.vertex, fragment: zmien(FLEET.fragment, [['void main() {', NASTROJ + '\nvoid main() {'], ['L = lamps(vL);', 'L = nastroj(lamps(vL));'], ['* vK.w * 1.2 /', '* vK.w * .55 /']]) });
/** Dymek z nazwa omija przeliczanie barw, a tutaj caly obraz jeszcze przez nie przejdzie. */
export const dymek = NOTE => ({ vertex: NOTE.vertex, fragment: zmien(NOTE.fragment, [[/\}\s*$/, ' gl_FragColor.rgb = pow(gl_FragColor.rgb, vec3(2.2)); }']]) });
