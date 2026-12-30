// Wyposazenie sterowni: krzesla, telefony, lampy, segregatory, drzwi i oswietlenie. Wszystko wchodzi do jednej siatki sali.
import { Place, Face, paint, bend, GLOW, TAU, RAD } from './bryla.js';
import { C } from './przyrzady.js';

const chrome = paint(C.chrome, { rough: 0.2, metal: 1 }), black = paint(0x202123, { rough: 0.42 }), steel = paint(0x8d9194, { rough: 0.35, metal: 1, layer: 'steel' });
const K = 0.5;

/** Krzeslo z chromowanych rurek z siedziskiem ze skaju. */
export function chair(m, p, hide = 0x232427) {
  const skin = paint(hide, { layer: 'hide', rough: 0.44, bump: 0.8 }), at = (x, y, z) => p.at(x, y, z), r = 0.011;
  m.box(p.move(0, 0.43, 0.01), 0.45, 0.055, 0.43, skin, { r: 0.022, k: K }); const b = p.move(0, 0.66, 0.235).turn('x', 0.16); m.box(b, 0.42, 0.27, 0.045, skin, { r: 0.020, k: K });
  for (const s of [-1, 1]) m.tube(bend([at(s * 0.205, 0.90, 0.285), at(s * 0.205, 0.46, 0.215), at(s * 0.215, 0.012, 0.245), at(s * 0.215, 0.012, -0.20), at(s * 0.205, 0.43, -0.17)], 0.05), r, 8, chrome, { k: K, close: true });
  for (const [y, z] of [[0.425, -0.16], [0.425, 0.17]]) m.tube([at(-0.205, y, z), at(0.205, y, z)], 0.009, 6, chrome, { k: K });
}
/** Fotel na kolkach. */
export function armchair(m, p, hide = 0x2a2c30, high = 0.42) {
  const skin = paint(hide, { layer: 'hide', rough: 0.5, bump: 0.8 }); m.box(p.move(0, 0.43, 0), 0.50, 0.085, 0.48, skin, { r: 0.032, k: K }); m.box(p.move(0, 0.58, 0.225).turn('x', 0.14), 0.46, high, 0.07, skin, { r: 0.034, k: K });
  m.tube([p.at(0, 0.44, 0.20), p.at(0, 0.50, 0.265), p.at(0, 0.68, 0.265)], 0.018, 8, black, { k: K }); m.lathe(p.move(0, 0, 0), [[0.03, 0.10], [0.03, 0.30], [0.022, 0.31], [0.022, 0.44]], 14, chrome, { k: K });
  for (let k = 0; k < 5; k++) { const q = p.turn('y', k / 5 * TAU); m.tube([q.at(0, 0.115, 0), q.at(0, 0.085, 0.27)], 0.016, 6, black, { k: K, close: true }); m.lathe(new Place(q.at(-0.022, 0.030, 0.27), q.y, q.x, q.z), [[0.03, 0], [0.03, 0.044]], 12, black, { k: K }); }
  for (const s of [-1, 1]) { m.tube(bend([p.at(s * 0.22, 0.46, 0.02), p.at(s * 0.29, 0.47, 0.02), p.at(s * 0.29, 0.66, 0.05)], 0.04), 0.011, 6, black, { k: K }); m.box(p.move(s * 0.29, 0.655, 0.04), 0.055, 0.03, 0.25, black, { r: 0.012, k: K }); }
}
/** Aparat telefoniczny z tarcza albo z przyciskami. */
export function phone(m, p, hex = 0xe2dcc6, keys = false) {
  const c = paint(hex, { rough: 0.24 }), d = paint(0x25262a, { rough: 0.3 }); m.slab(new Place(p.at(0.105, 0, 0.10), [-p.z[0], -p.z[1], -p.z[2]], p.y, p.x).move(0, 0, -0.21), [[0, 0], [0.20, 0], [0.20, 0.075], [0.165, 0.082], [0.02, 0.028], [0, 0.02]], 0.21, c, { k: K, back: true });
  const q = p.move(0, 0.055, 0.005).turn('x', 20 * RAD); if (keys) for (let i = 0; i < 12; i++) m.box(q.move((i % 3 - 1) * 0.024, 0.0, (Math.floor(i / 3) - 1.2) * 0.022), 0.017, 0.008, 0.015, d, { r: 0.002, k: K, skip: 'y' });
  else { m.lathe(q, [[0.048, 0], [0.048, 0.007], [0.046, 0.009], [0.022, 0.009], [0.021, 0.013], [0, 0.0135]], 24, d, { k: K }); for (let i = 0; i < 10; i++) { const a = (i * 27 - 60) * RAD; m.lathe(q.move(Math.cos(a) * 0.034, 0.0094, Math.sin(a) * 0.034), [[0.0072, 0], [0, 0.0004]], 8, c, { k: K }); } }
  const h = 0.092; m.tube(bend([p.at(-0.10, h, -0.062), p.at(-0.075, h + 0.022, -0.062), p.at(0.075, h + 0.022, -0.062), p.at(0.10, h, -0.062)], 0.03), 0.014, 10, c, { k: K, close: true }); for (const s of [-1, 1]) m.lathe(p.move(s * 0.098, h - 0.018, -0.062), [[0.022, 0], [0.026, 0.006], [0.024, 0.022], [0.012, 0.030]], 14, c, { k: K });
  const cord = []; for (let k = 0; k <= 60; k++) { const t = k / 60, a = k * 1.9; cord.push(p.at(-0.10 - 0.06 * Math.sin(t * 3.1) + 0.006 * Math.cos(a), 0.012 + 0.006 * Math.sin(a) + 0.05 * (1 - t) ** 4, -0.05 + 0.13 * t)); } m.tube(cord, 0.0022, 4, c, { k: 0.3 });
}
/** Lampka biurkowa na przegubach. */
export function deskLamp(m, p, coat = black) {
  m.lathe(p, [[0.085, 0], [0.085, 0.014], [0.078, 0.022], [0.02, 0.026], [0.014, 0.05]], 24, coat, { k: K }); const a = p.at(0, 0.05, 0), b = p.at(-0.16, 0.36, 0.02), c = p.at(0.12, 0.56, 0.05); for (const d of [-0.012, 0.012]) { m.tube([p.at(0, 0.05, d), p.at(-0.16, 0.36, 0.02 + d)], 0.005, 6, coat, { k: K }); m.tube([p.at(-0.16, 0.36, 0.02 + d), p.at(0.12, 0.56, 0.05 + d)], 0.005, 6, coat, { k: K }); }
  for (const q of [a, b, c]) m.lathe(new Place([q[0] - p.z[0] * 0.02, q[1], q[2] - p.z[2] * 0.02], p.x, p.z, [-p.y[0], -p.y[1], -p.y[2]]), [[0, 0], [0.016, 0], [0.016, 0.04], [0, 0.04]], 10, coat, { k: K });
  const h = new Place(c, p.x, p.y, p.z).turn('z', 0.42).move(0.02, -0.15, 0); m.lathe(h, [[0.088, 0], [0.080, 0.045], [0.050, 0.10], [0.034, 0.12], [0.030, 0.17], [0.020, 0.185], [0, 0.187]], 24, coat, { k: K }); m.lathe(h, [[0, 0.092], [0.045, 0.092], [0.076, 0.044], [0.0862, 0.0015], [0.088, 0]], 24, paint(0xe9e6da, { rough: 0.5 }), { k: K }); m.lathe(h, [[0, 0.02], [0.022, 0.026], [0.03, 0.045], [0.02, 0.075], [0.016, 0.092]], 14, paint(0xf3efe0, { rough: 0.3 }), { k: K });
}
const BINDERS = [0x2f3e63, 0x7a2b26, 0x2f5a40, 0x3a3b3f, 0x8c6d3a, 0xd9d3bf];
/** Rzad segregatorow z grzbietami ku z. Oddaje plyty grzbietow, zeby bylo na czym pisac. */
export function binders(m, p, list, seed = 0) {
  let x = 0; return list.map((w, k) => { const h = 0.315 - 0.004 * ((k * 7 + seed) % 5), c = paint(BINDERS[(k * 5 + seed) % BINDERS.length], { rough: 0.55, layer: 'hide', bump: 0.5 }), lean = k === list.length - 1 && list.length > 2 ? 0.10 : 0, q = p.move(x + w / 2, 0, -0.14).turn('z', lean), f = m.box(q, w - 0.002, h, 0.28, c, { r: 0.004, k: K }); x += w; const face = f.Z; m.quad(face.place.move(face.w / 2, face.h * 0.62, 0.0006), -w * 0.36, -0.05, w * 0.36, 0.05, paint(0xe9e4d2, { rough: 0.8 }), { k: K }); m.lathe(new Place(face.place.at(face.w / 2, 0.045, -0.001), face.place.x, face.place.z, [-face.place.y[0], -face.place.y[1], -face.place.y[2]]), [[0.0125, 0], [0.0125, 0.002], [0.0095, 0.002], [0.0095, 0.0005], [0, 0.0005]], 12, chrome, { k: K }); return face; });
}
/** Kartka albo otwarty dziennik. */
export const sheet = (m, p, w, h, hex = 0xefece0) => m.box(p, w, 0.0016, h, paint(hex, { rough: 0.85, bump: 0.1 }), { k: 0.8 }).Y;
export function journal(m, p) { for (const s of [-1, 1]) m.box(p.move(s * 0.108, 0, 0).turn('z', -s * 0.03), 0.212, 0.012, 0.30, paint(0xeeead9, { rough: 0.85 }), { r: 0.002, k: 0.7 }); m.box(p.move(0, 0, 0), 0.45, 0.003, 0.315, paint(0x5a2622, { rough: 0.6, layer: 'hide' }), { k: K }); }
export function pen(m, p, hex = 0x24408c) { const q = new Place(p.o, p.y, p.x, [-p.z[0], -p.z[1], -p.z[2]]); m.lathe(q.move(0.0045, 0, 0), [[0.0006, 0], [0.0040, 0.012], [0.0044, 0.02], [0.0044, 0.13], [0.0030, 0.138], [0, 0.138]], 8, paint(hex, { rough: 0.25 }), { k: 0.3 }); }
/** Szklanka herbaty w metalowym koszyczku. */
export function tea(m, p) { m.lathe(p, [[0.030, 0], [0.034, 0.010], [0.034, 0.055], [0.0325, 0.055]], 20, chrome, { k: K }); m.lathe(p, [[0.031, 0.055], [0.033, 0.095], [0.0315, 0.095], [0.030, 0.075], [0, 0.075]], 20, paint(0x7a3a12, { rough: 0.05 }), { k: K }); m.tube(bend([p.at(0.034, 0.050, 0), p.at(0.066, 0.052, 0), p.at(0.066, 0.014, 0), p.at(0.034, 0.012, 0)], 0.02), 0.0032, 6, chrome, { k: K }); }
export function bin(m, p, hex = 0x3a3d40) { m.lathe(p, [[0.105, 0], [0.135, 0.30], [0.139, 0.302], [0.136, 0.306]], 20, paint(hex, { rough: 0.5 }), { k: K }); m.lathe(p, [[0, 0.02], [0.103, 0.02], [0.132, 0.30]].reverse(), 20, paint(0x1a1b1d), { k: K }); }
export function extinguisher(m, p) { const red = paint(0xb8221a, { rough: 0.24 }); m.lathe(p, [[0, 0], [0.066, 0.002], [0.074, 0.012], [0.074, 0.40], [0.055, 0.45], [0.022, 0.475], [0.022, 0.50]], 20, red, { k: K }); m.box(p.move(0, 0.50, 0), 0.05, 0.03, 0.03, black, { r: 0.004, k: K }); m.tube(bend([p.at(0.02, 0.51, 0), p.at(0.10, 0.50, 0.02), p.at(0.10, 0.16, 0.03)], 0.05), 0.009, 7, black, { k: K, close: true }); m.quad(p.move(0, 0.24, 0.0752), -0.04, -0.05, 0.04, 0.05, paint(0xe7e1cc), { k: K }); }

/** Raster swietlowkowy we wnece sufitu: poczatek ukladu w srodku otworu, y w dol sali. */
export function luminaire(m, x, y, z, w, d, { fins = [5, 5], spare = false, deep = 0.075 } = {}) {
  const up = new Place([x, y, z], [1, 0, 0], [0, 0, 1], [0, -1, 0]), tin = paint(0xd9dcdc, { rough: 0.24, metal: 0.85 }), white = paint(0xeef0ee, { rough: 0.4 }), a = w / 2, b = d / 2;
  m.quad(up.move(0, 0, -deep), -a, -b, a, b, paint(spare ? 0xfff0d2 : 0xfdfcf4, { glow: GLOW.main, bump: 0 }), { k: 0.3 });
  for (const [s, q, l] of [[1, up.turn('y', Math.PI / 2), b], [-1, up.turn('y', -Math.PI / 2), b]]) m.quad(q.move(0, 0, -a), s > 0 ? 0 : -deep, -l, s > 0 ? deep : 0, l, white, { k: 0.5 }); const t = up.turn('x', -Math.PI / 2); m.quad(t.move(0, 0, -b), -a, 0, a, deep, white, { k: 0.5 }); const u = up.turn('x', Math.PI / 2); m.quad(u.move(0, 0, -b), -a, -deep, a, 0, white, { k: 0.5 });
  const fin = (p, l) => { for (const s of [1, -1]) m.quad(s > 0 ? p : p.turn('y', Math.PI), -l, -0.032, l, 0, tin, { k: 0.4 }); };
  for (let k = 1; k < fins[0]; k++) fin(new Place([x - a + w * k / fins[0], y + 0.031, z], [0, 0, 1], [0, 1, 0], [-1, 0, 0]), b); for (let k = 1; k < fins[1]; k++) fin(new Place([x, y + 0.031, z - b + d * k / fins[1]], [1, 0, 0], [0, 1, 0], [0, 0, 1]), a);
  const rim = 0.012; for (const [px, pz, w0, d0] of [[0, -b - rim / 2, w + 2 * rim, rim], [0, b + rim / 2, w + 2 * rim, rim], [-a - rim / 2, 0, rim, d], [a + rim / 2, 0, rim, d]]) m.box(new Place([x + px, y - 0.004, z + pz]), w0, 0.004, d0, white, { k: 0.5, skip: 'Y' });
}
/** Sufit z plyt 60 x 60 cm z otworami na oprawy: `lamps` to lista [kolumna, wiersz, ile kolumn, ile wierszy]. */
export function ceiling(m, x0, z0, nx, nz, y, coat, lamps, o = {}) {
  const S = 0.6, taken = (c, r) => lamps.some(([a, b, w, h]) => c >= a && c < a + w && r >= b && r < b + h);
  for (let r = 0; r < nz; r++) for (let c = 0; c < nx;) { if (taken(c, r)) { c++; continue; } let e = c; while (e < nx && !taken(e, r)) e++; const p = new Place([x0 + c * S, y, z0 + r * S], [1, 0, 0], [0, 0, 1], [0, -1, 0]); m.quad(p, 0, 0, (e - c) * S, S, coat, { k: 0.6, shift: [0, 0] }); c = e; }
  for (const [a, b, w, h] of lamps) luminaire(m, x0 + (a + w / 2) * S, y, z0 + (b + h / 2) * S, w * S - 0.03, h * S - 0.03, { fins: [Math.round(w * 5), Math.round(h * 5)], ...o });
}
/** Lampa awaryjna nad drzwiami albo na scianie: swieci bez sieci. */
export function spareLamp(m, p) { m.box(p.move(0, 0, 0.035), 0.30, 0.12, 0.07, paint(0xd8d8d2, { rough: 0.4 }), { r: 0.006, k: K, skip: 'z' }); m.quad(p.move(0, 0.06, 0.0705), -0.125, -0.042, 0.125, 0.042, paint(0xffe2ae, { glow: GLOW.spare, bump: 0 }), { k: 0.4 }); }
/** Zegar scienny: tarcza i obudowa; wskazowki sa przyrzadami. */
export function wallClock(H, face, x, y, r = 0.16) {
  const { mold: m, ink } = H, p = face.place.move(x, y, 0), q = new Place(p.o, p.x, p.z, [-p.y[0], -p.y[1], -p.y[2]]); m.lathe(q, [[r + 0.018, 0], [r + 0.018, 0.035], [r + 0.010, 0.042], [r, 0.040], [r, 0.028]], 40, paint(0x2b2d30, { rough: 0.3 }), { k: K }); m.poly(p.move(0, 0, 0.028), Array.from({ length: 40 }, (_, k) => [r * Math.cos(k / 40 * TAU), r * Math.sin(k / 40 * TAU)]), paint(0xf1f0e8, { rough: 0.35 }), { k: 0.8 }); const f = new Face(p.move(-r, -r, 0.0285), 2 * r, 2 * r); f.light = () => face.light(x, y - r * 1.6);
  for (let k = 0; k < 60; k++) { const a = k * 6 * RAD, big = k % 5 === 0, s = Math.sin(a), c = Math.cos(a); ink.line(f, r + s * r * 0.95, r + c * r * 0.95, r + s * r * (big ? 0.85 : 0.90), r + c * r * (big ? 0.85 : 0.90), big ? 0.007 : 0.0026, 0x1a1b1d); if (big) ink.text(f, k / 5 || 12, r + s * r * 0.69, r + c * r * 0.69, r * 0.17); }
  for (const [sig, w, l, z] of [['hand.h', 0.016, 0.50, 0.031], ['hand.m', 0.011, 0.78, 0.0325], ['hand.s', 0.004, 0.84, 0.034]]) { H.sig.id(sig, 0); H.put('hand', face, x, y, { place: p.move(0, 0, z), sig, size: [w, r * l, 1] }); }
  H.hit(face, x, y, 2 * r, 2 * r, { d: 0.045, passive: true, name: 'Zegar: czas od początku', show: () => H.time ?? '' }); return f;
}
/** Tabliczka wyjscia, swieci zawsze. */
export function exit(H, face, x, y) { const f = H.mold.box(face.place.move(x, y, 0.02), 0.36, 0.15, 0.04, paint(0x0f7a3c, { glow: GLOW.always }), { r: 0.004, centre: true, k: K, skip: 'z', front: paint(0x0f7a3c, { glow: GLOW.always }) }).Z; H.label(f, 'WYJŚCIE', f.w / 2, f.h / 2, 0.045, { color: 0xffffff, glow: 200, room: 0.28 }); }
/** Kratka wentylacji w suficie. */
export function grille(m, x, y, z) { const p = new Place([x, y - 0.003, z], [1, 0, 0], [0, 0, 1], [0, -1, 0]); m.box(p.move(0, 0, 0), 0.56, 0.56, 0.006, paint(0x9a9e9f, { rough: 0.4 }), { centre: true, k: 0.6, skip: 'z' }); for (let k = 0; k < 12; k++) m.quad(p.move(0, -0.25 + k * 0.0455, 0.0034).turn('x', 0.0), -0.26, -0.010, 0.26, 0.010, paint(0x17181a, { rough: 0.7 }), { k: 0.4 }); }
/** Sciana z drzwiami: otwor, oscieznica, zegar, telefon na scianie, gasnica. */
export function backWall(H, W, h, D, plaster, foot, z = -2.4, lampY = 2.55, { xs = [-3.2, 3.2], side = 2.6, sign = 0.36 } = {}) {
  const m = H.mold, p = new Place([0, 0, -0.14], [-1, 0, 0], [0, 1, 0], [0, 0, -1]), a = D.width / 2; m.quad(p, a, 0.1, W, h, plaster, { k: 0.7 }); const f = m.quad(p, -W, 0.1, -a, h, plaster, { k: 0.7 }), top = m.quad(p, -a, D.height, a, h, plaster, { k: 0.7 }); for (const s of [-1, 1]) m.quad(p.move(0, 0, 0.012), s > 0 ? a + 0.09 : -W, 0, s > 0 ? W : -a - 0.09, 0.1, foot, { k: 0.4 });
  const jamb = paint(0x6b7276, { rough: 0.4 }); for (const s of [-1, 1]) { m.box(p.move(s * (a + 0.035), 0, 0.012), 0.09, D.height + 0.07, 0.05, jamb, { r: 0.004, k: 0.6 }); m.quad(new Place([s * a, 0, s > 0 ? 0 : -0.14], [0, 0, -s], [0, 1, 0], [-s, 0, 0]).move(s > 0 ? 0 : -0.14, 0), 0, 0, 0.14, D.height, jamb, { k: 0.6 }); } m.box(p.move(0, D.height, 0.012), D.width - 0.02, 0.07, 0.05, jamb, { r: 0.004, k: 0.6 }); m.quad(new Place([-a, D.height, 0], [1, 0, 0], [0, 0, 1], [0, -1, 0]), 0, -0.14, D.width, 0, jamb, { k: 0.5 });
  H.wallBack = f; exit(H, top, a, sign); const clock = new Face(p.move(-W, 0.1), W - a, h - 0.1); clock.light = (u, v) => f.light(u, v); H.back = clock; for (const x of xs) spareLamp(m, p.move(-x, lampY, 0)); for (const s of [-1, 1]) { spareLamp(m, new Place([s * W, side, z], [0, 0, s], [0, 1, 0], [-s, 0, 0])); }
}
export { chrome, black, steel, Face };
