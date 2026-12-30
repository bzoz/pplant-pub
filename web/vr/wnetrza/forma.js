// Bryly wnetrz: sciany, maszyny i drobiazgi w metrach, y w gore. Kazda plaszczyzna ma swoj plat na mapie swiatla, ktora wypieka Blender
// (tools/blender/wnetrza). Uklad platow liczy sie z samej kolejnosci bryl, wiec strona i Blender dostaja dokladnie ten sam.
import * as THREE from 'three';

export const TAU = Math.PI * 2;
/** Faktury z `faktury.js`: kolejnosc jak w tablicy na karcie. */
export const F = { gladki: 0, tynk: 1, beton: 2, plytki: 3, zywica: 4, ryfel: 5, szczotka: 6, oslona: 7, odlew: 8, trapez: 9, lino: 10, glazura: 11, kable: 12, krata: 13 };
/** Bok kafla kazdej z nich w metrach, a na koncu brud. */
export const KAFEL = [1, 3, 3.6, 1.2, 2.5, 0.5, 0.6, 1.2, 0.8, 1.2, 2, 0.9, 0.6, 0.4, 6];
/** Skad swieci to, co swieci: nic, lampy z sieci, lampy awaryjne, dzien za oknem, zawsze (akumulator), poswiata basenu, koguty alarmu. */
export const G = { nic: 0, lampy: 1, awaryjne: 2, dzien: 3, stale: 4, basen: 5, alarm: 6 };
/** Do czego sluzy trojkat: tylko z bliska, zawsze, tylko z daleka, drobiazg. */
export const USE = { near: 0, always: 1, far: 2, tiny: 3 };

/** Farba: barwa i material. `skala` rozciaga fakture, `brud` mowi, ile na niej zaciekow i kurzu. */
export function farba(c, o = {}) {
  return { c: [(c >> 16) & 255, (c >> 8) & 255, c & 255], tex: o.tex ?? 0, rough: o.rough ?? 0.5, metal: o.metal ?? 0, glow: o.glow ?? 0, grupa: o.grupa ?? 0, skala: o.skala ?? 1, brud: o.brud ?? 0.35 };
}

const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], len = a => Math.hypot(a[0], a[1], a[2]), unit = a => { const l = len(a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
export const vec = { sub, add, dot, cross, len, unit };
/** Uklad, w ktorym `d` jest osia. */
function frame(d) { const t = unit(d), a = Math.abs(t[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0], u = unit(cross(a, t)); return [u, cross(t, u), t]; }
/** Numery 0..n co mniej wiecej `k`, zawsze z pierwszym i ostatnim. */
const every = (n, k) => { const m = Math.max(1, Math.round(n / k)); return Array.from({ length: m + 1 }, (_, i) => Math.round(n * i / m)); };
export const random = seed => { let a = seed >>> 0; return () => { a = a + 0x6d2b79f5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; };

/** Jedna siatka: wierzcholki, trojkaty i to, do czego sluza. */
class Kosz {
  constructor() { this.n = this.m = 0; const N = 1 << 13; this.P = new Float32Array(3 * N); this.N = new Int8Array(4 * N); this.U = new Float32Array(2 * N); this.K = new Float32Array(2 * N); this.C = new Int32Array(N); this.T = new Uint8Array(4 * N); this.S = new Uint8Array(4 * N); this.I = new Uint32Array(3 * N); this.Q = new Uint8Array(N); this.Z = new Uint8Array(N); this.R = new Uint32Array(N); this.g = 0; this.G = 0; }
  more() { for (const k of ['P', 'N', 'U', 'K', 'C', 'T', 'S']) { const a = this[k], b = new a.constructor(a.length * 2); b.set(a); this[k] = b; } }
  wide() { for (const k of ['I', 'Q', 'Z', 'R']) { const a = this[k], b = new a.constructor(a.length * 2); b.set(a); this[k] = b; } }
}

export class Forma {
  /** `gest`: ile punktow mapy swiatla przypada na metr; `bok`: szerokosc mapy. */
  constructor({ gest = 10, bok = 2048 } = {}) {
    this.gest = gest; this.bok = bok; this.kosze = { stale: new Kosz() }; this.k = this.kosze.stale; this.cw = []; this.ch = []; this.tasmy = {}; this.tasma = null; this.kopia = 0; this.use = null;
    this.M = [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]; this.skala = 1; this.dom = 1; this.step = 7;
    /** Sala wlacza to na poczatku: czesci z `czesci.js` dostaja mocowania, luki rur sa gladsze. Bez tego bryla zostaje dawna i pasuje do starej mapy swiatla. */
    this.mocno = false;
    // To, co widzi reszta gry: lampy do wypieku, przeszkody, podlogi, zywe wskazniki i napisy.
    this.lampy = []; this.mury = []; this.podlogi = []; this.zywe = []; this.napisy = []; this.sr = new Map();
  }
  // ---- Uklad i kolejnosc ---------------------------------------------------------------------------------------
  /** Wszystko, co powstanie w `f`, stoi w punkcie `p` i jest obrocone o `yaw` wokol pionu (potem `pitch` i `roll`), w skali `k`. */
  at(p, f, { yaw = 0, pitch = 0, roll = 0, k = 1 } = {}) {
    const m = this.M, s = this.skala, [cy, sy, cp, sp, cr, sr] = [Math.cos(yaw), Math.sin(yaw), Math.cos(pitch), Math.sin(pitch), Math.cos(roll), Math.sin(roll)];
    // Kolumny obrotu Ry * Rx * Rz.
    const R = [cy * cr + sy * sp * sr, cp * sr, -sy * cr + cy * sp * sr, -cy * sr + sy * sp * cr, cp * cr, sy * sr + cy * sp * cr, sy * cp, -sp, cy * cp], q = new Array(12);
    for (let c = 0; c < 3; c++) for (let r = 0; r < 3; r++) q[3 * c + r] = k * (m[r] * R[3 * c] + m[3 + r] * R[3 * c + 1] + m[6 + r] * R[3 * c + 2]);
    for (let r = 0; r < 3; r++) q[9 + r] = m[r] * p[0] + m[3 + r] * p[1] + m[6 + r] * p[2] + m[9 + r];
    this.M = q; this.skala = s * k; try { f(this); } finally { this.M = m; this.skala = s; }
  }
  do(p) { const m = this.M; return [m[0] * p[0] + m[3] * p[1] + m[6] * p[2] + m[9], m[1] * p[0] + m[4] * p[1] + m[7] * p[2] + m[10], m[2] * p[0] + m[5] * p[1] + m[8] * p[2] + m[11]]; }
  kier(n) { const m = this.M; return unit([m[0] * n[0] + m[3] * n[1] + m[6] * n[2], m[1] * n[0] + m[4] * n[1] + m[7] * n[2], m[2] * n[0] + m[5] * n[1] + m[8] * n[2]]); }
  /** Osobna siatka na szklo, kraty, napisy albo to, co sie rusza. */
  w(nazwa, f) { const was = this.k; this.k = this.kosze[nazwa] ??= new Kosz(); try { f(); } finally { this.k = was; } }
  /** Powtorzony fragment bierze plat swiatla po pierwszym; `wzor` wskazuje, ktory egzemplarz wypieka Blender. */
  jak(klucz, f, wzor) {
    const was = this.tasma, kop = this.kopia, nagrana = this.tasmy[klucz]; this.kopia = kop || ((wzor === undefined ? !!nagrana : !wzor) ? 1 : 0);
    this.tasma = nagrana ? { l: nagrana, i: 0, gra: true } : { l: [], over: was }; try { f(); } finally { if (!nagrana) this.tasmy[klucz] = this.tasma.l; this.tasma = was; this.kopia = kop; }
  }
  /** Bryly, ktorych wypiek w ogole nie widzi: ani nie lapia swiatla, ani nie rzucaja cienia. */
  poza(f) { const kop = this.kopia; this.kopia = 2; try { f(); } finally { this.kopia = kop; } }
  z(use, f) { const was = this.use; this.use = use; try { f(); } finally { this.use = was; } }
  drobne(f) { const was = this.use; this.use = USE.tiny; try { f(); } finally { this.use = was; } }
  /** Gestosc swiatla razy `d` dla wszystkiego w `f`. */
  rzadko(d, f) { const was = this.dom; this.dom *= d; try { f(); } finally { this.dom = was; } }
  /** Drobiazgi na wiekszej plaszczyznie biora swiatlo z jednego jej punktu, wiec nie zajmuja mapy. */
  na(c, a, b, f) { const was = this.stala, kop = this.kopia; this.stala = [c, a, b]; this.kopia ||= 1; try { f(); } finally { this.stala = was; this.kopia = kop; } }
  plat(w, h, d = 1) {
    if (this.stala) return this.stala[0]; const t = this.tasma; if (t?.gra) return t.l[t.i++] ?? 0; const g = this.gest * this.skala * this.dom * d, c = v => Math.min(1000, Math.max(2, Math.ceil(v * g)));
    const id = this.cw.push(c(w)) - 1; this.ch.push(c(h)); for (let q = t; q && !q.gra; q = q.over) q.l.push(id); return id;
  }

  /** Obwod w metrach faktury, dobrany tak, zeby wzor zszedl sie po pelnym obrocie: na walcu nie widac wtedy szwu. */
  szew(R, a, f) { if (a < TAU - 1e-6) return R; const k = KAFEL[f.tex] ?? 1, s = this.skala * f.skala, n = Math.round(a * R * s / k); return n ? n * k / (a * s) : R; }
  // ---- Wierzcholki ---------------------------------------------------------------------------------------------
  /** Wierzcholek: polozenie, normalna, faktura w metrach, plat i miejsce na nim (0..1). */
  v(p, n, u, v, f, c, a, b) {
    const k = this.k, i = k.n++; if (3 * i + 3 > k.P.length) k.more(); const q = this.do(p), m = this.kier(n), s = this.skala * f.skala; if (this.stala) [c, a, b] = this.stala;
    k.P[3 * i] = q[0]; k.P[3 * i + 1] = q[1]; k.P[3 * i + 2] = q[2]; for (let r = 0; r < 3; r++) k.N[4 * i + r] = Math.round(127 * m[r]);
    k.U[2 * i] = u * s; k.U[2 * i + 1] = v * s; k.C[i] = c; k.K[2 * i] = a; k.K[2 * i + 1] = b;
    k.T[4 * i] = f.c[0]; k.T[4 * i + 1] = f.c[1]; k.T[4 * i + 2] = f.c[2]; k.T[4 * i + 3] = Math.round(255 * Math.min(1, f.glow));
    k.S[4 * i] = f.tex + 16 * f.grupa; k.S[4 * i + 1] = Math.round(255 * f.rough); k.S[4 * i + 2] = Math.round(255 * f.metal); k.S[4 * i + 3] = Math.round(255 * f.brud); return i;
  }
  tri(a, b, c, use = USE.always) {
    const k = this.k, P = k.P, N = k.N, o = 3 * k.m; if (o + 3 > k.I.length) k.wide();
    // Kolejnosc wynika z normalnych, wiec bryly nie musza jej pilnowac.
    const e = [P[3 * b] - P[3 * a], P[3 * b + 1] - P[3 * a + 1], P[3 * b + 2] - P[3 * a + 2]], g = [P[3 * c] - P[3 * a], P[3 * c + 1] - P[3 * a + 1], P[3 * c + 2] - P[3 * a + 2]], x = cross(e, g); if (dot(x, x) < 1e-16) return;
    const s = x[0] * (N[4 * a] + N[4 * b] + N[4 * c]) + x[1] * (N[4 * a + 1] + N[4 * b + 1] + N[4 * c + 1]) + x[2] * (N[4 * a + 2] + N[4 * b + 2] + N[4 * c + 2]);
    k.I[o] = a; k.I[o + 1] = s >= 0 ? b : c; k.I[o + 2] = s >= 0 ? c : b; k.R[k.m] = k.g; k.Q[k.m] = this.use ?? use; k.Z[k.m++] = this.kopia;
  }
  /** Trojkaty z bliska i z daleka z jednego `f` zastepuja sie nawzajem, wiec zawsze przelaczaja sie razem. */
  razem(f) { const k = this.k, was = k.g; k.g = ++k.G; f(); k.g = was; }
  czw(a, b, c, d, use) { this.tri(a, b, c, use); this.tri(a, c, d, use); }
  /** Siatka oczek: z bliska wszystkie, z daleka tylko co `r`-ty wiersz i co `c`-ta kolumna. */
  oczka(at, rows, cols, r = 1, c = 1) {
    if (this.use !== null || r <= 1 && c <= 1) { for (let j = 0; j < rows; j++) for (let i = 0; i < cols; i++) this.czw(at(j, i), at(j, i + 1), at(j + 1, i + 1), at(j + 1, i)); return; }
    const R = every(rows, r), C = every(cols, c); for (let q = 0; q + 1 < R.length; q++) this.razem(() => {
      for (let j = R[q]; j < R[q + 1]; j++) for (let i = 0; i < cols; i++) this.czw(at(j, i), at(j, i + 1), at(j + 1, i + 1), at(j + 1, i), USE.near);
      for (let i = 0; i + 1 < C.length; i++) this.czw(at(R[q], C[i]), at(R[q], C[i + 1]), at(R[q + 1], C[i + 1]), at(R[q + 1], C[i]), USE.far); });
  }

  // ---- Bryly ---------------------------------------------------------------------------------------------------
  /** Prostokat od rogu `o` wzdluz `u` i `v`. */
  plyta(o, u, v, n, f, { uv = [0, 0], d = 1 } = {}) {
    const lu = len(u), lv = len(v), c = this.plat(lu, lv, d); const q = [[0, 0], [1, 0], [1, 1], [0, 1]].map(([a, b]) => this.v(add(add(o, u, a), v, b), n, uv[0] + a * lu, uv[1] + b * lv, f, c, a, b)); this.czw(...q); return c;
  }
  /** Prostopadloscian. `bez` wymienia pominiete sciany ('-y+x'; boki siegaja wtedy do samego brzegu, wiec nic nie odstaje od posadzki), `faza` scina krawedzie, `mur` czyni go przeszkoda, `f` moze byc lista farb dla scian -x +x -y +y -z +z. */
  box(a, b, f, { bez = '', faza = 0, mur = false, d = 1 } = {}) {
    const lo = [0, 1, 2].map(i => Math.min(a[i], b[i])), hi = [0, 1, 2].map(i => Math.max(a[i], b[i])), z = Math.min(faza, ...[0, 1, 2].map(i => (hi[i] - lo[i]) / 2.2)), G = [], ids = [], NAMES = 'xyz';
    if (mur) this.mur(lo, hi); const jest = (i, s) => !bez.includes((s ? '+' : '-') + NAMES[i]) && (Array.isArray(f) ? f[2 * i + s] : f), Z = [0, 1, 2].map(i => [jest(i, 0) ? z : 0, jest(i, 1) ? z : 0]);
    for (let i = 0; i < 3; i++) for (const s of [0, 1]) {
      const m = jest(i, s); if (!m) continue; const [e, g] = i === 1 ? [0, 2] : i === 0 ? [2, 1] : [0, 1], n = [0, 0, 0]; n[i] = s ? 1 : -1;
      const c = ids[2 * i + s] = this.plat(hi[e] - lo[e], hi[g] - lo[g], d), id = []; for (const [x, y] of [[0, 0], [1, 0], [1, 1], [0, 1]]) { const p = [0, 0, 0]; p[i] = s ? hi[i] : lo[i]; p[e] = x ? hi[e] - Z[e][1] : lo[e] + Z[e][0]; p[g] = y ? hi[g] - Z[g][1] : lo[g] + Z[g][0]; id.push(this.v(p, n, p[e], p[g], m, c, x, y)); }
      this.czw(...id); if (z) G[2 * i + s] = { c, m, i, s, e, g, n };
    }
    if (z) for (let i = 0; i < 3; i++) { const [j, k] = [(i + 1) % 3, (i + 2) % 3]; for (const s of [0, 1]) for (const t of [0, 1]) {
      // Sciecie miedzy scianami j i k, rownolegle do osi i: swiatlo bierze z brzegu pierwszej z nich.
      const A = G[2 * j + s], B = G[2 * k + t]; if (!A || !B) continue; const q = []; for (const [side, l] of [[A, 0], [A, 1], [B, 1], [B, 0]]) { const p = [0, 0, 0]; p[i] = l ? hi[i] - Z[i][1] : lo[i] + Z[i][0]; p[j] = s ? hi[j] : lo[j]; p[k] = t ? hi[k] : lo[k]; if (side === A) p[k] += t ? -z : z; else p[j] += s ? -z : z;
        const uv = A.e === i ? [l, t] : [t, l]; q.push(this.v(p, side.n, p[A.e], p[A.g] + (side === B ? z : 0), A.m, A.c, ...uv)); } this.czw(...q);
    } }
    return ids;
  }
  /** Walec albo stozek miedzy punktami. `kon`: ktore denka zamknac (0, 1 albo oba). */
  walec(a, b, r, f, { r1 = r, n = 16, kon = [0, 1], d = 1, uv = 0 } = {}) {
    const t = sub(b, a), L = len(t); if (L < 1e-5) return; const [u, v, w] = frame(t), k = (r - r1) / L, s = Math.hypot(1, k), R = Math.max(r, r1), O = this.szew(R, TAU, f), c = this.plat(TAU * R, L, d), z = this.k.n;
    for (let j = 0; j < 2; j++) for (let i = 0; i <= n; i++) { const q = TAU * i / n, e = add(add([0, 0, 0], u, Math.cos(q)), v, Math.sin(q)), h = j ? r1 : r; this.v(add(add(a, w, L * j), e, h), add(e, w, k / s), q * O, uv + L * j, f, c, i / n, j); }
    this.oczka((j, i) => z + j * (n + 1) + i, 1, n, 1, n > 10 ? n / Math.max(6, Math.round(n / (R > 0.6 ? 1.7 : 2.6))) : 1);
    const id = [c]; for (const e of kon) id[1 + e] = this.kolo(e ? b : a, w, e ? r1 : r, f, { n, z: e ? 1 : -1, u, v, d }); return id;
  }
  /** Denko: kolo o normalnej `w` (razy `z`). `r0` robi z niego pierscien. */
  kolo(o, w, r, f, { n = 16, z = 1, r0 = 0, d = 1, u, v } = {}) {
    if (r < 1e-5) return 0; if (!u) [u, v] = frame(w); const m = w.map(q => q * z), c = this.plat(2 * r, 2 * r, d), at = (q, h) => { const x = Math.cos(q), y = Math.sin(q); return this.v(add(add(o, u, h * x), v, h * y), m, h * x, h * y, f, c, 0.5 + 0.5 * x * h / r, 0.5 + 0.5 * y * h / r); };
    if (r0 > 0) { const l = this.k.n; for (let i = 0; i <= n; i++) { at(TAU * i / n, r0); at(TAU * i / n, r); } this.oczka((j, i) => l + 2 * i + j, 1, n, 1, n > 10 ? 2.6 : 1); return c; }
    const l = this.k.n; for (let i = 0; i < n; i++) at(TAU * i / n, r); const small = this.use === null && n > 10; this.razem(() => { for (let i = 1; i < n - 1; i++) this.tri(l, l + i, l + i + 1, small ? USE.near : USE.always);
    if (small) { const q = every(n, 2.6); for (let i = 1; i + 2 < q.length; i++) this.tri(l, l + q[i], l + q[i + 1], USE.far); } }); return c;
  }
  /** Rura wzdluz lamanej z lukami o promieniu `luk`; zwraca droge (punkty, kierunki, odleglosci). */
  rura(pts, r, f, { luk = 2.5 * r, n = 16, kon = [0, 1], d = 1, step = this.step } = {}) {
    const w = droga(pts, luk, step), c = this.plat(TAU * r, w.s.at(-1), d), z = this.k.n, L = w.s.at(-1); let u = frame(w.t[0])[0]; const ends = [], O = this.szew(r, TAU, f);
    w.p.forEach((p, j) => { const t = w.t[j]; u = unit(add(u, t, -dot(u, t))); const v = cross(t, u); if (j === 0 || j === w.p.length - 1) ends.push([p, t, u, v]); for (let i = 0; i <= n; i++) { const q = TAU * i / n, e = add(add([0, 0, 0], u, Math.cos(q)), v, Math.sin(q)); this.v(add(p, e, r), e, q * O, w.s[j], f, c, i / n, w.s[j] / L); } });
    this.oczka((j, i) => z + j * (n + 1) + i, w.p.length - 1, n, w.p.length > 3 && r < 0.15 ? 2 : 1, n > 8 ? n / Math.max(6, Math.round(n / (r > 0.3 ? 1.5 : 2.2))) : 1); // Grube rury widac z daleka: ich luki nie moga byc kanciaste.
    for (const e of kon) { const [p, t, u, v] = ends[e]; this.kolo(p, t, r, f, { n, z: e ? 1 : -1, u, v, d }); } return w;
  }
  /**
   * Bryla obrotowa z obrysu [[promien, wysokosc], ...] (otwartego albo zamknietego). Normalne patrza na lewo od kierunku obrysu;
   * `na` odwraca je. `os`: 'x', 'y' albo 'z'; `kat`: wycinek [od, do] w radianach; `ostro`: od ilu stopni krawedz jest ostra.
   */
  obrot(l, f, { os = 'y', o = [0, 0, 0], n = 32, na = 1, kat = [0, TAU], ostro = 35, d = 1, farby, dal } = {}) {
    dal ??= l.some(q => q[0] > 1) ? 1.7 : 2.6;
    const P = (r, h, s, c) => os === 'y' ? [o[0] + r * c, o[1] + h, o[2] + r * s] : os === 'x' ? [o[0] + h, o[1] + r * c, o[2] + r * s] : [o[0] + r * c, o[1] + r * s, o[2] + h], N = (r, h, s, c) => os === 'y' ? [r * c, h, r * s] : os === 'x' ? [h, r * c, r * s] : [r * c, r * s, h];
    const m = l.length - 1, e = [], lim = Math.cos(ostro * Math.PI / 180); for (let i = 0; i < m; i++) { const q = [l[i + 1][0] - l[i][0], l[i + 1][1] - l[i][1]], L = Math.hypot(...q) || 1e-9; e.push([q[1] / L * na, -q[0] / L * na, L]); }
    const ring = l[0][0] === l[m][0] && l[0][1] === l[m][1], full = Math.abs(kat[1] - kat[0] - TAU) < 1e-6; let i = 0;
    while (i < m) { // Odcinki, ktore przechodza w siebie gladko, dziela jeden plat.
      let j = i; while (j + 1 < m && e[j][0] * e[j + 1][0] + e[j][1] * e[j + 1][1] > lim && (farby?.[j] ?? f) === (farby?.[j + 1] ?? f)) j++;
      const run = l.slice(i, j + 2), S = [0]; for (let k = i; k <= j; k++) S.push(S.at(-1) + e[k][2]); const R = Math.max(...run.map(q => q[0])), T = S.at(-1), a = kat[1] - kat[0], c = this.plat(a * R, T, d), g = farby?.[i] ?? f, O = this.szew(R, a, g), norm = run.map((q, k) => { const A = k ? e[i + k - 1] : (ring && i === 0 && e[m - 1][0] * e[0][0] + e[m - 1][1] * e[0][1] > lim ? e[m - 1] : e[i]), B = k < run.length - 1 ? e[i + k] : A, x = [A[0] + B[0], A[1] + B[1]], h = Math.hypot(...x) || 1; return [x[0] / h, x[1] / h]; });
      // Dno i pokrywa maja fakture w kratke, a nie w promienie; walec miedzy nimi zwykla. Mapa swiatla zostaje jedna.
      const plaski = k => Math.abs(e[i + k][1]) > 0.62 && R > 0.05; for (let p = 0; p < run.length - 1;) {
        let t = p; while (t + 1 < run.length - 1 && plaski(t + 1) === plaski(p)) t++; const z = this.k.n, dno = plaski(p), od = run[p][0] < run[t + 1][0] ? p : t + 1;
        for (let k = p; k <= t + 1; k++) { const q = run[k], ile = run[od][0] + Math.abs(S[k] - S[od]); for (let u = 0; u <= n; u++) { const w = kat[0] + a * u / n, s = Math.sin(w), co = Math.cos(w); this.v(P(q[0], q[1], s, co), N(norm[k][0], norm[k][1], s, co), dno ? ile * co : w * O, dno ? ile * s : S[k], g, c, u / n, S[k] / T); } }
        this.oczka((k, u) => z + k * (n + 1) + u, t - p + 1, n, run.length > 4 ? 2 : 1, n > 8 ? dal : 1); p = t + 1; } i = j + 1;
    }
    return full;
  }
  /** Graniastoslup z obrysu [x, y] miedzy z0 i z1; `gladko` laczy boki o malym zalamaniu. `dziury`: obrysy otworow. */
  slup(l, z0, z1, f, { dziury = [], ostro = 35, bok = f, d = 1, bez = '' } = {}) {
    const A = l => l.reduce((a, p, i) => { const q = l[(i + 1) % l.length]; return a + p[0] * q[1] - q[0] * p[1]; }, 0); if (A(l) < 0) l = [...l].reverse(); dziury = dziury.map(h => A(h) > 0 ? [...h].reverse() : h);
    const all = [...l, ...dziury.flat()], X = all.map(p => p[0]), Y = all.map(p => p[1]), lo = [Math.min(...X), Math.min(...Y)], hi = [Math.max(...X), Math.max(...Y)], T = THREE.ShapeUtils.triangulateShape(l.map(p => new THREE.Vector2(...p)), dziury.map(h => h.map(p => new THREE.Vector2(...p))));
    for (const [z, s, n] of [[Math.min(z0, z1), -1, '-z'], [Math.max(z0, z1), 1, '+z']]) { if (bez.includes(n)) continue; const c = this.plat(hi[0] - lo[0], hi[1] - lo[1], d), b = this.k.n; for (const p of all) this.v([p[0], p[1], z], [0, 0, s], p[0], p[1], f, c, (p[0] - lo[0]) / (hi[0] - lo[0]), (p[1] - lo[1]) / (hi[1] - lo[1])); for (const t of T) this.tri(b + t[0], b + t[1], b + t[2]); }
    for (const h of [l, ...dziury]) this.pas(h, z0, z1, bok, { ostro, d });
  }
  /** Same boki graniastoslupa wokol zamknietego obrysu. */
  pas(h, z0, z1, f, { ostro = 35, d = 1, na = 1, otwarty = false } = {}) {
    const n = h.length, m = otwarty ? n - 1 : n, e = h.map((p, i) => { const q = h[(i + 1) % n], L = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1e-9; return [(q[1] - p[1]) / L * na, -(q[0] - p[0]) / L * na, L]; }), lim = Math.cos(ostro * Math.PI / 180), H = Math.abs(z1 - z0), same = (a, b) => a[0] * b[0] + a[1] * b[1] > lim; let i = 0;
    while (i < m) {
      let j = i; while (j + 1 < m && same(e[j], e[j + 1])) j++; const S = [0]; for (let k = i; k <= j; k++) S.push(S.at(-1) + e[k][2]); const T = S.at(-1), c = this.plat(T, H, d), z = this.k.n;
      for (let k = i; k <= j + 1; k++) { const p = h[k % n], a = e[(k + n - 1) % n], b = e[k % n], A = k === i ? (!otwarty && same(a, b) ? a : b) : a, B = k === j + 1 ? (!otwarty && same(a, b) ? b : a) : b, x = [A[0] + B[0], A[1] + B[1]], g = Math.hypot(...x) || 1; for (const [w, t] of [[z0, 0], [z1, 1]]) this.v([p[0], p[1], w], [x[0] / g, x[1] / g, 0], S[k - i], w, f, c, S[k - i] / T, t); }
      this.oczka((a, b) => z + 2 * b + a, 1, j - i + 1, 1, j - i > 5 ? 2 : 1); i = j + 1;
    }
  }
  /** Powloka przez kolejne obrysy o tej samej liczbie punktow; normalne licza sie z siatki i patrza od srodka obrysow. */
  powloka(rings, f, { zamkniety = true, d = 1, na = 1, r = 2, c = 2 } = {}) {
    const m = rings.length, n = rings[0].length, cols = zamkniety ? n : n - 1, S = [0], W = Array.from({ length: m }, () => [0]);
    for (let j = 1; j < m; j++) { let s = 0; for (let i = 0; i < n; i++) s += len(sub(rings[j][i], rings[j - 1][i])); S.push(S.at(-1) + s / n); } let wide = 0; for (let j = 0; j < m; j++) { for (let i = 1; i <= cols; i++) W[j].push(W[j].at(-1) + len(sub(rings[j][i % n], rings[j][i - 1]))); wide = Math.max(wide, W[j].at(-1)); }
    const id = this.plat(wide, S.at(-1), d), z = this.k.n, P = (j, i) => rings[Math.min(m - 1, Math.max(0, j))][zamkniety ? (i + n) % n : Math.min(n - 1, Math.max(0, i))], mid = rings.map(q => q.reduce((a, p) => add(a, p, 1 / n), [0, 0, 0]));
    for (let j = 0; j < m; j++) for (let i = 0; i <= cols; i++) { const p = P(j, i); let g = unit(cross(sub(P(j, i + 1), P(j, i - 1)), sub(P(j + 1, i), P(j - 1, i)))); if (dot(g, sub(p, mid[j])) * na < 0) g = g.map(q => -q); this.v(p, g, W[j][i], S[j], f, id, W[j][i] / (W[j].at(-1) || 1), S[j] / S.at(-1)); }
    this.oczka((j, i) => z + j * (cols + 1) + i, m - 1, cols, r, c); return id;
  }
  kula(o, r, f, { n = 16, m = n >> 1, k = [1, 1, 1], d = 1, od = 0, do: to = Math.PI } = {}) {
    const c = this.plat(TAU * r, Math.PI * r, d), z = this.k.n; for (let j = 0; j <= m; j++) for (let i = 0; i <= n; i++) { const a = od + (to - od) * j / m, b = TAU * i / n, e = [Math.sin(a) * Math.cos(b), Math.cos(a), Math.sin(a) * Math.sin(b)]; this.v([o[0] + r * k[0] * e[0], o[1] + r * k[1] * e[1], o[2] + r * k[2] * e[2]], [e[0] / k[0], e[1] / k[1], e[2] / k[2]], b * r, a * r, f, c, i / n, j / m); }
    this.oczka((j, i) => z + j * (n + 1) + i, m, n, 2, 2);
  }
  /** Belka prostokatna miedzy punktami: `w` wszerz i `h` w gore. */
  belka(a, b, w, h, f, { kon = true, d = 1, up } = {}) {
    const t = sub(b, a), L = len(t); if (L < 1e-5) return; let [u, v] = frame(t); if (up) { u = unit(cross(up, unit(t))); v = cross(unit(t), u); } const P = (l, x, y) => add(add(add(a, t, l), u, x * w / 2), v, y * h / 2);
    for (const [n, e, s, W] of [[u, v, 1, h], [u, v, -1, h], [v, u, 1, w], [v, u, -1, w]]) { const c = this.plat(L, W, d), q = [[0, -1], [1, -1], [1, 1], [0, 1]].map(([l, y]) => this.v(n === u ? P(l, s, y) : P(l, y, s), n.map(k => k * s), l * L, (y + 1) / 2 * W, f, c, l, (y + 1) / 2)); this.czw(...q); }
    if (kon) for (const l of [0, 1]) { const c = this.plat(w, h, d), n = unit(t).map(k => k * (l ? 1 : -1)); this.czw(...[[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([x, y]) => this.v(P(l, x, y), n, x * w / 2, y * h / 2, f, c, (x + 1) / 2, (y + 1) / 2))); }
  }
  /** Dwuteownik miedzy punktami: `h` wysokosc, `w` szerokosc polki. */
  dwuteownik(a, b, h, w, f, { t = 0.02, up = [0, 1, 0], d = 1 } = {}) {
    const e = unit(sub(b, a)); if (Math.abs(dot(e, up)) > 0.9) up = [1, 0, 0]; const u = unit(cross(up, e)), v = cross(e, u), at = (p, y) => add(p, v, y); for (const s of [-1, 1]) this.belka(at(a, s * (h - t) / 2), at(b, s * (h - t) / 2), w, t, f, { up: v, d }); this.belka(a, b, t, h - 2 * t, f, { up: v, d, kon: false });
  }

  // ---- To, po czym sie chodzi i o co sie opiera ------------------------------------------------------------------
  /** Przeszkoda: prostopadloscian w biezacym ukladzie. */
  mur(lo, hi) { const c = this.do([(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2]), u = this.kier([1, 0, 0]), k = this.skala; this.mury.push({ x: c[0], z: c[2], hx: Math.abs(hi[0] - lo[0]) / 2 * k, hz: Math.abs(hi[2] - lo[2]) / 2 * k, c: u[0], s: u[2], y0: c[1] - Math.abs(hi[1] - lo[1]) / 2 * k, y1: c[1] + Math.abs(hi[1] - lo[1]) / 2 * k }); }
  /** Przeszkoda okragla. */
  slupek(o, r, h) { const c = this.do(o), k = this.skala; this.mury.push({ x: c[0], z: c[2], r: r * k, y0: c[1], y1: c[1] + h * k }); }
  /** Miejsce do chodzenia: prostokat w x i z o wysokosci `y`, a dla schodow `y1` na koncu wzdluz osi `os`. */
  podloga(x0, z0, x1, z1, y, { y1 = y, os = 'x' } = {}) { const a = this.do([(x0 + x1) / 2, y, (z0 + z1) / 2]), u = this.kier([1, 0, 0]), k = this.skala; this.podlogi.push({ x: a[0], z: a[2], hx: Math.abs(x1 - x0) / 2 * k, hz: Math.abs(z1 - z0) / 2 * k, c: u[0], s: u[2], y: a[1], dy: (y1 - y) * k, os }); }
  /** Okragla podloga; `bez` to otwory [x0, z0, x1, z1] w ukladzie sali, a `r0` otwor w srodku. */
  krag(o, r, y, r0 = 0, bez = []) { const c = this.do([o[0], y, o[1]]); this.podlogi.push({ x: c[0], z: c[2], r: r * this.skala, r0: r0 * this.skala, y: c[1], dy: 0, bez }); }
  /** Lampa do wypieku: prostokat `w` na `h` o srodku `p`, swieci wzdluz `n` moca `moc` [W na metr kwadratowy] w barwie `c`. */
  lampa(p, n, w, h, moc, c = [1, 1, 1], zestaw = 'lampy') { if (!this.kopia) this.lampy.push({ p: this.do(p), n: this.kier(n), u: this.kier(Math.abs(n[1]) > 0.9 ? [1, 0, 0] : unit(cross([0, 1, 0], n))), w: w * this.skala, h: h * this.skala, moc, c, zestaw }); }
  /** Napis na scianie albo maszynie: srodek, normalna, gora i rozmiar w metrach; `styl` wybiera tlo. Tekst tlumaczy `words.js`, a miejsce na obrazku z napisami znajduje `napisy.js`. */
  napis(tekst, p, n, w, h, styl = 'tablica', up = [0, 1, 0], o = {}) {
    n = unit(n); const u = unit(cross(up, n)), v = cross(n, u), f = { c: [255, 255, 255], tex: 0, rough: o.rough ?? 0.45, metal: 0, glow: o.glow ?? 0, grupa: o.grupa ?? 0, skala: 1, brud: 0 };
    const was = this.use; this.use = Math.min(w, h) < 0.12 ? USE.tiny : null; this.w('napisy', () => this.plyta(add(add(p, u, -w / 2), v, -h / 2), u.map(q => q * w), v.map(q => q * h), n, f, { d: 0.5 })); this.use = was; this.napisy.push({ tekst, w: w * this.skala, h: h * this.skala, styl });
  }
  /** Zywy element: wskazowka zegara albo lampka. `co` mowi, jaka liczbe pokazuje (`zywe.js`). */
  zywy(rodzaj, p, n, o, up = [0, 1, 0]) { this.zywe.push({ rodzaj, p: this.do(p), n: this.kier(n), up: this.kier(up), k: this.skala, ...o }); }

  // ---- Koniec --------------------------------------------------------------------------------------------------
  /** Uklada platy na mapie: polkami od najwyzszych. Zwraca wysokosc mapy. */
  uloz() {
    const n = this.cw.length, W = this.bok, id = Array.from({ length: n }, (_, i) => i); for (let i = 0; i < n; i++) if (this.ch[i] > this.cw[i]) { this.kr ??= new Uint8Array(n); this.kr[i] = 1; [this.cw[i], this.ch[i]] = [this.ch[i], this.cw[i]]; }
    this.kr ??= new Uint8Array(n); id.sort((a, b) => this.ch[b] - this.ch[a] || this.cw[b] - this.cw[a] || a - b); const X = this.cx = new Uint16Array(n), Y = this.cy = new Uint16Array(n), polki = []; let top = 0;
    for (const i of id) { const w = this.cw[i] + 2, h = this.ch[i] + 2; let best = null; for (const p of polki) if (W - p.x >= w && h <= p.h && (!best || p.h < best.h)) best = p; if (!best) { best = { x: 0, y: top, h }; top += h; polki.push(best); } X[i] = best.x + 1; Y[i] = best.y + 1; best.x += w; if (W - best.x < 4) polki.splice(polki.indexOf(best), 1); }
    return this.wys = top;
  }
  /** Miejsce punktu (a, b) platu `c` na mapie, 0..1. */
  mapa(c, a, b) { if (this.kr[c]) [a, b] = [b, a]; return [(this.cx[c] + a * this.cw[c]) / this.bok, (this.cy[c] + b * this.ch[c]) / this.H]; }
  /** Siatki dla strony. `H` to wysokosc mapy swiatla. */
  gotowe(H) {
    if (!this.cx) this.uloz(); this.H = H; const out = {};
    for (const [nazwa, k] of Object.entries(this.kosze)) {
      if (!k.m) continue; const n = k.n, L = new Uint16Array(2 * n); for (let i = 0; i < n; i++) { const [x, y] = this.mapa(k.C[i], k.K[2 * i], k.K[2 * i + 1]); L[2 * i] = Math.round(65535 * x); L[2 * i + 1] = Math.round(65535 * y); }
      const g = new THREE.BufferGeometry(), A = (n, a, s, z = false) => g.setAttribute(n, new THREE.BufferAttribute(a, s, z)); A('position', k.P.slice(0, 3 * n), 3); A('normal', k.N.slice(0, 4 * n), 4, true); A('aUv', k.U.slice(0, 2 * n), 2); A('aMapa', L, 2, true); A('aBarwa', k.T.slice(0, 4 * n), 4, true); A('aRodzaj', k.S.slice(0, 4 * n), 4);
      const { index, list } = kawalki(k); g.setIndex(new THREE.BufferAttribute(n > 65535 ? index : new Uint16Array(index), 1)); g.boundingBox = new THREE.Box3().setFromArray(k.P.subarray(0, 3 * n)); out[nazwa] = { g, list, trojkaty: k.m };
    }
    return out;
  }
  /** To samo dla Blendera: surowe tablice bez powtorzonych kopii w mapie. */
  dane(H) {
    if (!this.cx) this.uloz(); this.H = H; const out = {};
    for (const [nazwa, k] of Object.entries(this.kosze)) { const L = new Float32Array(2 * k.n); for (let i = 0; i < k.n; i++) { const [x, y] = this.mapa(k.C[i], k.K[2 * i], k.K[2 * i + 1]); L[2 * i] = x; L[2 * i + 1] = y; } out[nazwa] = { P: k.P.slice(0, 3 * k.n), L, T: k.T.slice(0, 4 * k.n), S: k.S.slice(0, 4 * k.n), I: k.I.slice(0, 3 * k.m), Q: k.Q.slice(0, k.m), Z: k.Z.slice(0, k.m) }; }
    return out;
  }
}

/** Dzieli siatke na kostki po 8 m. W kazdej leza po kolei trojkaty z bliska, stale, z daleka i drobiazgi. */
function kawalki(k, bok = 8) {
  // Grupa zamiennikow (`razem`) idzie w calosci do kostki, w ktorej lezy jej srodek: inaczej na granicy kostek robilyby sie dziury.
  const mid = new Float64Array(4 * (k.G + 1)); for (let t = 0; t < k.m; t++) { const g = 4 * k.R[t]; if (!g) continue; for (let e = 0; e < 3; e++) { const v = 3 * k.I[3 * t + e]; for (let r = 0; r < 3; r++) mid[g + r] += k.P[v + r]; } mid[g + 3] += 3; }
  const all = new Map(), key = new Int32Array(k.m); for (let t = 0; t < k.m; t++) { const G = 4 * k.R[t]; const a = 3 * k.I[3 * t], b = 3 * k.I[3 * t + 1], c = 3 * k.I[3 * t + 2], P = k.P; let q = 0; const lo = [], hi = []; for (let r = 0; r < 3; r++) { lo[r] = Math.min(P[a + r], P[b + r], P[c + r]); hi[r] = Math.max(P[a + r], P[b + r], P[c + r]); q = q * 64 + 32 + Math.floor((G ? mid[G + r] / mid[G + 3] : (lo[r] + hi[r]) / 2) / bok); }
    // Wielkie plaszczyzny osobno, zeby nie rozciagaly kawalkow z drobiazgami.
    if (Math.max(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]) > 2.5 * bok && !G) q = -1 - q; let g = all.get(q); if (!g) all.set(q, g = { lo: [1e9, 1e9, 1e9], hi: [-1e9, -1e9, -1e9], n: [0, 0, 0, 0], at: 0 }); key[t] = q; g.n[k.Q[t]]++; for (let r = 0; r < 3; r++) { g.lo[r] = Math.min(g.lo[r], lo[r]); g.hi[r] = Math.max(g.hi[r], hi[r]); } }
  const list = [...all.values()], index = new Uint32Array(3 * k.m); let at = 0; for (const g of list) { g.at = at; g.z = [0]; for (let r = 0; r < 4; r++) g.z.push(g.z[r] + g.n[r]); at += g.z[4]; g.p = g.z.slice(0, 4); }
  for (let t = 0; t < k.m; t++) { const g = all.get(key[t]), o = 3 * (g.at + g.p[k.Q[t]]++); index[o] = k.I[3 * t]; index[o + 1] = k.I[3 * t + 1]; index[o + 2] = k.I[3 * t + 2]; } return { index, list };
}

/** Droga rury: lamana z zaokraglonymi rogami. */
export function droga(pts, luk, step = 7) {
  const p = [], t = [], s = []; const put = (q, d) => { s.push(p.length ? s.at(-1) + len(sub(q, p.at(-1))) : 0); p.push(q); t.push(d); }, n = pts.length; let from = pts[0];
  for (let i = 0; i + 1 < n; i++) {
    const d = unit(sub(pts[i + 1], pts[i])); if (i === 0) put(from, d); if (i + 2 >= n) { put(pts[n - 1], d); break; }
    const e = unit(sub(pts[i + 2], pts[i + 1])), c = Math.min(1, Math.max(-1, dot(d, e))), a = Math.acos(c); if (a < 0.01) { put(pts[i + 1], d); continue; }
    const room = Math.min(len(sub(pts[i + 1], from)), len(sub(pts[i + 2], pts[i + 1])) * (i + 3 >= n ? 1 : 0.5)) * 0.98, h = Math.min(luk * Math.tan(a / 2), room), R = h / Math.tan(a / 2), A = add(pts[i + 1], d, -h), w = unit(add(e, d, -c)), O = add(A, w, R), m = Math.max(2, Math.ceil(a / (Math.PI / 2) * step));
    if (len(sub(A, p.at(-1))) > 1e-4) put(A, d); for (let k = 1; k <= m; k++) { const q = a * k / m; put(add(add(O, w, -R * Math.cos(q)), d, R * Math.sin(q)), unit(add(add([0, 0, 0], d, Math.cos(q)), w, Math.sin(q)))); } from = p.at(-1);
  }
  return { p, t, s };
}
/** Okrag, zaokraglony prostokat i luk jako listy punktow [x, y]. */
export const okrag = (x, y, r, n = 32) => Array.from({ length: n }, (_, i) => [x + r * Math.cos(TAU * i / n), y + r * Math.sin(TAU * i / n)]);
export const prost = (x0, y0, x1, y1) => [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
export function owal(x0, y0, x1, y1, r, n = 6) { const l = []; for (const [x, y, a] of [[x1 - r, y1 - r, 0], [x0 + r, y1 - r, 1], [x0 + r, y0 + r, 2], [x1 - r, y0 + r, 3]]) for (let i = 0; i <= n; i++) { const q = Math.PI / 2 * (a + i / n); l.push([x + r * Math.cos(q), y + r * Math.sin(q)]); } return l; }
