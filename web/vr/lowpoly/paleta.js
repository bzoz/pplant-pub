// Barwy stylu low-poly: farby, pory dnia i lampy z realistycznego widoku 2D (`src/day.rs`, `src/real.wgsl`).
import * as THREE from 'three';

/** Uniformy nieba i farby. Szum farby nie schodzi ponizej 2,5 cm: z bliska widac pedzel, z daleka tylko barwe scianki. */
export const uniforms = {
  // `uRdza`: 0 w kosmosie, bo bez powietrza nic nie rdzewieje (`world.js`).
  uRdza: { value: 1 }, uPix: { value: 0.5 }, uNie: { value: new Float32Array(12) }, uChm: { value: new Float32Array(12) },
  // Ksiezyc: azymut i wysokosc w stopniach, jego swiatlo na niebie.
  uKs: { value: new THREE.Vector4(-68, 15.5, 0, 0) }, uKsC: { value: new THREE.Color(1, 1, 1) },
};

/** Mapa swiatla latarni: podaje ja `world.js`, a czyta takze material bryl. */
export const latarnie = { uKin: { value: Array.from({ length: 6 }, () => new THREE.Vector4(0, 0, 0, 0)) } };
/** Lampy pod okapem: oprawy na scianach budynkow, a ich swiatlo na murze liczy shader. `lit` to farba lampy. */
export function kinkiety(c, lit) {
  latarnie.uKin.value.forEach((v, i) => { const h = c.houses[i]; h ? v.set(h.x0, h.x1, h.D, h.top) : v.set(0, 0, 0, 0); }); const s = c.s;
  for (const { x0, x1, D, top, los } of c.houses) {
    const row = (len, at) => { const n = Math.max(1, Math.round(len / 92)); for (let k = 0; k < n; k++) at(len * (k + 0.5) / n); }, one = (a, b, name, u) => s.with(los ? los(name, u) : null, () => s.box(a, b, lit)), y = top - 27;
    row(x1 - x0, u => { for (const e of [-1, 1]) one([x0 + u - 13, y, e > 0 ? D + 1 : -D - 9], [x0 + u + 13, y + 4, e > 0 ? D + 9 : -D - 1], e > 0 ? 'f' : 'b', u); });
    row(2 * D, u => { one([x0 - 9, y, u - D - 13], [x0 - 1, y + 4, u - D + 13], 'l', u); one([x1 + 1, y, u - D - 13], [x1 + 9, y + 4, u - D + 13], 'r', u); });
  }
}

// ---- Farby -----------------------------------------------------------------------------------------------------

/** Farby z nazwami (`C` w `parts.js`): beton, ciemna zielen, rdza i stal z widoku 2D. Trzecia liczba to faktura z `TEX`. */
const NAZWANE = {
  concrete: 0x8e8979, dome: 0x8b877a, dark: 0x5e5b52, floor: 0x74726a, green: 0x1f4f45, cream: 0x857f6e, blueSiding: 0x20493f, paleSiding: 0x4d5f57, deepSiding: 0x17382f, white: 0x9d9988, roof: 0x3a3632,
  steel: 0x67727e, vessel: 0x66727f, inside: 0x26303a, cryo: 0x2c6399, lead: 0x77766e, clad: 0x7f8990, frame: 0x3a4549, machine: 0x7b8b86, low: 0x647887, feed: 0x3b634d, navy: 0x2a4763, motor: 0x2f6349, yellow: 0xd39a1e, rail: 0xd09a2c, red: 0xa8381f, orange: 0xc05f24,
  copper: 0xb96a2c, plain: 0x7e888f, dryer: 0x47535b, shaft: 0xa9b2ba, blade: 0x9fa9b0, tube: 0x76858f, tile: 0x4f7a80, trousers: 0x26324a, helmet: 0xe0dccb,
};
export const paleta = C => { for (const k in NAZWANE) if (C[k]) { const v = NAZWANE[k]; C[k].c = [v >> 16, v >> 8 & 255, v & 255]; } C.inside.k[1] = C.cryo.k[1] = 60; C.lit.c = [255, 226, 160]; C.lit.glow = 190; return C; };
/** Farby pisane liczba: [barwa, faktura, jasnosc wlasna]. */
const LICZBOWE = { 0x9fa39d: [0x474d4b, 15], 0xc9c9c0: [0x8a8a80, 14], 0xc3c7c4: [0x8a8a80, 14], 0xd98f3c: [0xf0a148], 0xb23524: [0x8f3421], 0xe6e2d8: [0xa29c8b], 0x6f7f88: [0x54636a], 0xd8d2c4: [0x8f8a7a], 0xb4412f: [0x8f3421], 0x66793f: [0x4c6b30], 0x728549: [0x4c6b30], 0xffe0a8: [0xffdc98], 0xffd9a0: [0xffdc98] };
export function farba(color, o) {
  const c = typeof color === 'number' ? color : (color[0] << 16) + (color[1] << 8) + color[2], q = LICZBOWE[c]; if (q) return [q[0], q[1] === undefined ? o : { ...o, tex: q[1] }];
  // Reszta: przygaszona i odrobine cieplejsza w cieniu, jak pod lampami.
  const r = c >> 16, g = c >> 8 & 255, b = c & 255, l = 0.3 * r + 0.55 * g + 0.15 * b, k = o?.glow ? 1 : 0.80, d = 0.86; return [[l + (r - l) * d, l + (g - l) * d, l + (b - l) * d].map((v, i) => Math.max(0, Math.min(255, Math.round(v * k * [1.02, 1, 0.97][i])))), o];
}

// ---- Pora dnia -------------------------------------------------------------------------------------------------

const od = (az, el) => { const d = Math.PI / 180; return new THREE.Vector3(Math.cos(az * d) * Math.cos(el * d), Math.sin(el * d), Math.sin(az * d) * Math.cos(el * d)); };
/** Barwy nieba (od zenitu po horyzont) i chmur (cien u gory i przy horyzoncie, swiatlo u gory i przy horyzoncie) z `src/day.rs`. */
const NIEBA = {
  dusk: [[0.034, 0.066, 0.130, 0.065, 0.165, 0.235, 0.225, 0.385, 0.395, 0.66, 0.50, 0.38], [0.055, 0.085, 0.150, 0.16, 0.26, 0.31, 0.14, 0.24, 0.32, 0.62, 0.52, 0.44], 1],
  night: [[0.020, 0.034, 0.075, 0.042, 0.105, 0.155, 0.125, 0.225, 0.245, 0.30, 0.27, 0.25], [0.035, 0.055, 0.100, 0.10, 0.165, 0.205, 0.09, 0.155, 0.215, 0.30, 0.29, 0.29], 1.1],
  day: [[0.10, 0.36, 0.64, 0.24, 0.53, 0.77, 0.50, 0.73, 0.86, 0.78, 0.88, 0.90], [0.46, 0.58, 0.72, 0.64, 0.73, 0.80, 0.92, 0.94, 0.95, 0.95, 0.96, 0.96], 0],
};
/** Podmienia pory dnia w `world.js`. Zmierzch jest pora, w ktorej stoi widok 2D. */
export function pory(T) {
  Object.assign(T.dusk, { sun: od(38, 40), light: [1.05, 1.45, 1.75], fill: [0.16, 0.235, 0.265], amb: [0.42, 0.62, 0.68], mix: 0, gain: 1, tint: [1, 1, 1], ground: [0.030, 0.040, 0.040], haze: [0.075, 0.145, 0.150], lamps: 1, stars: 1, posts: 1, show: 1.0 });
  Object.assign(T.night, { sun: od(38, 40), light: [0.55, 0.78, 1.0], fill: [0.080, 0.120, 0.150], amb: [0.20, 0.31, 0.36], mix: 0, gain: 1, tint: [1, 1, 1], ground: [0.015, 0.020, 0.022], haze: [0.028, 0.055, 0.062], lamps: 1, stars: 1, posts: 1, show: 1.0 });
  // W kosmosie slonce zostaje, a cien jest jasniejszy, zeby wnetrza silnika nie zlewaly sie z niebem.
  Object.assign(T.space, { fill: [0.21, 0.25, 0.32], amb: [0.44, 0.52, 0.64] });
  Object.assign(T.day, { sun: od(128.9, 46), light: [3.4, 3.1, 2.6], fill: [0.42, 0.50, 0.58], amb: [0.95, 1.0, 1.05], mix: 0, gain: 1, tint: [1, 1, 1], ground: [0.12, 0.13, 0.09], haze: [0.50, 0.66, 0.74], lamps: 0.6, stars: 0, posts: 0, show: 0.9 });
}
/** Barwy nieba ida za pora dnia; `k` to krok przejscia. */
export function niebo(key, k) {
  const [n, c, m] = NIEBA[key] ?? NIEBA.dusk, a = uniforms.uNie.value, b = uniforms.uChm.value; for (let i = 0; i < 12; i++) { a[i] += (n[i] - a[i]) * k; b[i] += (c[i] - b[i]) * k; } const q = uniforms.uKsC.value; q.setScalar(q.r + (m - q.r) * k); return Math.abs(a[7] - n[7]) > 1e-3;
}
