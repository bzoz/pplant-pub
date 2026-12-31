// Sito samodzielnych gogli: rysuje sie tylko to, co gracz moze w tej klatce zobaczyc. Obraz jest ten sam co bez niego, bo odpada wylacznie to, co lezy poza kadrem
// albo za sciana. Budynki to komory, a otwory w scianach (`c.otwory`) to drzwi miedzy nimi: z komory widac tylko ja sama i to, co wpada w ostroslup przez otwarte drzwi.
// Wszystko w ukladzie makiety (jednostki rysunku). Inne urzadzenia maja zapas mocy, wiec sita nie tworza (`tier.sito`).
import * as THREE from 'three';
import { shared } from './look.js';
import { many, put } from './chunks.js';
import { TOWN } from './world.js';

const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), DWOR = 1, WRAK = { hala: 0, rdzen: 2, dach: 3 };
/** Zapas przy drzwiach: rozstaw oczu, wstrzasy makiety i framugi. */
const LUZ = 4;

/** Budynki i obudowa jako komory. Kazda ma bit, wnetrze i obrys z grubosci sciany; bit 1 to dwor. */
export class Komory {
  constructor(c) {
    this.c = c; this.l = []; this.obrysy = []; const T = c.T, con = c.M.find('containment'), dodaj = o => { o.bit = 2 << this.l.length; this.l.push(o); return o; };
    if (con) this.con = dodaj({ x: con.cx, r: con.hw - 16, R: con.hw, y0: con.y0 + 16, y1: con.y1 - 16, Y0: con.y0, Y1: con.y1 });
    this.domy = c.houses.filter(h => !h.low).map(h => { this.obrysy.push([h.x0, h.x1, h.top, h.D]); return dodaj({ h, x0: h.x0 + T, x1: h.x1 - T, y1: h.top - 9, z: h.D - T }); });
    // Rura, ktora przechodzi przez wspolna sciane, nie lezy cala w zadnym z budynkow, ale lezy w obu naraz.
    if (this.domy.length === 2) { const [a, b] = this.obrysy; this.obrysy.push([Math.min(a[0], b[0]), Math.max(a[1], b[1]), Math.min(a[2], b[2]), Math.min(a[3], b[3])]); }
    this._otwory(); const W = shared.uWreck.value; this.zniszczone = () => W[WRAK.rdzen] >= 0 || W[WRAK.dach] >= 0;
  }
  /** Drzwi z listy otworow; przejscia dla gracza dochodza do niej dopiero przy pierwszym wejsciu na pomosty. */
  _otwory() {
    const { c } = this, con = c.M.find('containment'), W = shared.uWreck.value; this.drzwi = []; this.ile = c.otwory.length; for (const o of c.otwory) this._drzwi([o.x0, o.y0, o.z0], [o.x1, o.y1, o.z1], o.gdy);
    // Miedzy klinami dachu obudowy zostaja szpary, przez ktore widac hale, wiec jest otwarty zawsze, a nie dopiero po wybuchu. Hale wybuch otwiera od najnizszej wyrwy w gore.
    if (con) this._drzwi([con.cx - con.hw, con.y1 - 60, -con.hw], [con.cx + con.hw, con.y1 + 20, con.hw]);
    for (const { h } of this.domy) if (h.rwie !== undefined) this._drzwi([h.x0 - 12, h.rwie - 12, -h.D - 12], [h.x1 + 12, h.top + 20, h.D + 12], () => W[WRAK.hala] >= 0, this.con?.bit);
  }
  _drzwi(lo, hi, gdy, bez = 0) { const bity = this.maska(lo, hi) & ~bez; this.drzwi.push({ lo: lo.map(v => v - LUZ), hi: hi.map(v => v + LUZ), box: new THREE.Box3(V(...lo).addScalar(-LUZ), V(...hi).addScalar(LUZ)), bity, gdy }); }
  /** Z ktorych komor da sie zobaczyc prostopadloscian: z tych, do ktorych wnetrza siega, i z dworu, gdy wystaje z budynkow. */
  maska(lo, hi) {
    const o = this.con; let m = 0; if (o) {
      const dx = Math.max(lo[0] - o.x, 0, o.x - hi[0]), dz = Math.max(lo[2], 0, -hi[2]), blisko = Math.hypot(dx, dz), dalej = Math.hypot(Math.max(Math.abs(lo[0] - o.x), Math.abs(hi[0] - o.x)), Math.max(Math.abs(lo[2]), Math.abs(hi[2])));
      if (blisko < o.r + 1 && hi[1] > o.y0 - 1 && lo[1] < o.y1 + 1) m |= o.bit; if (dalej < o.R - 1 && lo[1] > o.Y0 + 1 && hi[1] < o.Y1 - 1) return m || this.wszystkie;
    }
    for (const d of this.domy) if (hi[0] > d.x0 - 1 && lo[0] < d.x1 + 1 && lo[1] < d.y1 + 1 && hi[2] > -d.z - 1 && lo[2] < d.z + 1) m |= d.bit;
    if (!this.obrysy.some(([a, b, y, D]) => lo[0] > a + 1 && hi[0] < b - 1 && hi[1] < y - 1 && lo[2] > 1 - D && hi[2] < D - 1)) m |= DWOR; return m || this.wszystkie;
  }
  get wszystkie() { return (2 << this.l.length) - 1; }
  /** W ktorej komorze jest oko; 0, gdy w scianie albo tuz przy niej. */
  gdzie({ x, y, z }) {
    const e = 1.5, o = this.con; if (o && y > o.Y0 - e && y < o.Y1 + e) { const r = Math.hypot(x - o.x, z); if (r < o.r - e && y > o.y0 + e && y < o.y1 - e) return o.bit; if (r < o.R + e) return 0; }
    for (const d of this.domy) if (x > d.x0 + e && x < d.x1 - e && y < d.y1 - e && Math.abs(z) < d.z - e) return d.bit;
    return this.obrysy.some(([a, b, t, D]) => x > a - e && x < b + e && y < t + e && Math.abs(z) < D + e) ? 0 : DWOR;
  }
}

/** Czy prostopadloscian siega do ostroslupa: `P` to plaszczyzny [x, y, z, d] skierowane do srodka. */
const siega = (P, lo, hi) => { for (const p of P) if ((p[0] > 0 ? p[0] * hi[0] : p[0] * lo[0]) + (p[1] > 0 ? p[1] * hi[1] : p[1] * lo[1]) + (p[2] > 0 ? p[2] * hi[2] : p[2] * lo[2]) < p[3]) return false; return true; };
const D = V(), X = V(), Y = V(), Q = V();
/** Ostroslup z oka `E` przez drzwi; pusta lista, gdy oko stoi w drzwiach. */
function stozek(E, { lo, hi }) {
  D.set((lo[0] + hi[0]) / 2 - E.x, (lo[1] + hi[1]) / 2 - E.y, (lo[2] + hi[2]) / 2 - E.z).normalize(); X.set(0, 1, 0); if (Math.abs(D.y) > 0.95) X.set(1, 0, 0); X.cross(D).normalize(); Y.crossVectors(D, X);
  let l = 1e9, r = -1e9, b = 1e9, t = -1e9, n = 1e9; for (let k = 0; k < 8; k++) { Q.set(k & 1 ? hi[0] : lo[0], k & 2 ? hi[1] : lo[1], k & 4 ? hi[2] : lo[2]).sub(E); const d = Q.dot(D); if (d < 1) return []; const u = Q.dot(X) / d, v = Q.dot(Y) / d; l = Math.min(l, u); r = Math.max(r, u); b = Math.min(b, v); t = Math.max(t, v); n = Math.min(n, d); }
  const p = (a, x, y, d = 0) => { Q.copy(D).multiplyScalar(a).addScaledVector(X, x).addScaledVector(Y, y); return [Q.x, Q.y, Q.z, Q.dot(E) + d]; }; return [p(-l, 1, 0), p(r, -1, 0), p(-b, 0, 1), p(t, 0, -1), p(1, 0, 0, n)];
}

/** Siatka swiata pocieta na kawalki kadrowane osobno. `klucz` mowi, do ktorego kawalka nalezy trojkat o srodku (x, y, z) w metrach. */
class Pocieta {
  constructor(mesh, U, klucz) {
    this.mesh = mesh; const g = mesh.geometry, P = g.attributes.position.array, I = g.index?.array, n = (I ?? P).length / (I ? 1 : 3) / 3, k = new Uint16Array(n), ile = [], v = i => I ? I[i] : i;
    for (let t = 0; t < n; t++) { const a = 3 * v(3 * t), b = 3 * v(3 * t + 1), c = 3 * v(3 * t + 2), q = k[t] = klucz((P[a] + P[b] + P[c]) / 3, (P[a + 1] + P[b + 1] + P[c + 1]) / 3, (P[a + 2] + P[b + 2] + P[c + 2]) / 3); ile[q] = (ile[q] ?? 0) + 1; }
    const list = this.list = [], od = []; let at = 0; ile.forEach((m, q) => { od[q] = at; list.push({ at, n: m, lo: [1e9, 1e9, 1e9], hi: [-1e9, -1e9, -1e9], q }); at += m; }); const po = new Map(list.map(q => [q.q, q])), idx = new Uint32Array(3 * n);
    for (let t = 0; t < n; t++) { const q = po.get(k[t]), o = 3 * od[k[t]]++; for (let e = 0; e < 3; e++) { const i = idx[o + e] = v(3 * t + e); for (let a = 0; a < 3; a++) { const w = P[3 * i + a] * U; if (w < q.lo[a]) q.lo[a] = w; if (w > q.hi[a]) q.hi[a] = w; } } }
    g.setIndex(new THREE.BufferAttribute(idx, 1)); pudla(list); many(mesh, list.length);
  }
}
const pudla = l => { for (const q of l) q.box = new THREE.Box3(V(...q.lo), V(...q.hi)); };
/** Sektor i pierscien wokol elektrowni. */
const sektor = (n, r) => (x, y, z) => { const d = Math.hypot(x, z); let j = 0; while (j < r.length && d > r[j]) j++; return j ? 1 + (j - 1) * n + Math.min(n - 1, Math.floor((Math.atan2(z, x) / (2 * Math.PI) + 0.5) * n)) : 0; };

/**
 * Las bez kopii wzorca: kazde drzewo ma tylko trojkaty swojego gatunku (wzorzec niesie swierk i korone naraz, a shader zapada zbedna czesc do punktu), a drzewa leza
 * sektorami, wiec jedno wywolanie rysuje te, ktore sa w kadrze. Bryly i shader sa te same.
 */
function las(w, U) {
  const L = w.las, src = [w.wood, ...L.dal], A = w.wood.geometry.attributes.aTree.array, K = w.wood.geometry.attributes.aKind.array, klucz = sektor(24, [90, 200, 420, 800]), ile = Math.min(w.trees, 5200), kawalki = new Map(), wz = src.map(m => { const p = m.geometry.attributes.position.array, c = m.geometry.attributes.aCzesc.array; return [0, 1].map(lisc => { const l = []; for (let v = 0; v < c.length; v += 3) { const k = Math.floor(c[v] + 0.02); if (k === 1 && lisc || k === 2 && !lisc) continue; for (let e = 0; e < 3; e++) l.push(p[3 * (v + e)], p[3 * (v + e) + 1], p[3 * (v + e) + 2], c[v + e]); } return l; }); });
  let i = 0, suma = 0; src.forEach((_, r) => { for (let j = 0; j < L.ile[r] && i < ile; j++, i++) { const w = wz[r][K[4 * i] > 3 ? 1 : 0], k = klucz(A[4 * i], 0, A[4 * i + 2]); let q = kawalki.get(k); if (!q) kawalki.set(k, q = { l: [] }); q.l.push(i, r); suma += w.length / 4; } });
  const P = new Float32Array(3 * suma), C = new Float32Array(suma), T = new Float32Array(4 * suma), G = new Float32Array(4 * suma), list = []; let v = 0; for (const [, q] of [...kawalki].sort((a, b) => a[0] - b[0])) {
    const o = { at: v / 3, lo: [1e9, 1e9, 1e9], hi: [-1e9, -1e9, -1e9] }; for (let e = 0; e < q.l.length; e += 2) {
      const i = 4 * q.l[e], w = wz[q.l[e + 1]][K[i] > 3 ? 1 : 0], h = A[i + 3]; for (let a = 0; a < w.length; a += 4, v++) { P[3 * v] = w[a]; P[3 * v + 1] = w[a + 1]; P[3 * v + 2] = w[a + 2]; C[v] = w[a + 3]; for (let b = 0; b < 4; b++) { T[4 * v + b] = A[i + b]; G[4 * v + b] = K[i + b]; } }
      for (const [a, d, u] of [[0, 0.75, 0.75], [1, 0.3, 1.1], [2, 0.75, 0.75]]) { o.lo[a] = Math.min(o.lo[a], (A[i + a] - d * h) * U); o.hi[a] = Math.max(o.hi[a], (A[i + a] + u * h) * U); }
    } o.n = v / 3 - o.at; list.push(o);
  }
  const g = new THREE.BufferGeometry(); for (const [n, a, k] of [['position', P, 3], ['aCzesc', C, 1], ['aTree', T, 4], ['aKind', G, 4]]) g.setAttribute(n, new THREE.BufferAttribute(a, k)); pudla(list); return { g, list };
}
/** Ten sam material z tymi samymi wartosciami: sama kopia mialaby wlasne, ktorych nikt nie ustawia. */
function blizniak(m) { const u = m.uniforms, k = new THREE.ShaderMaterial(); m.uniforms = {}; k.copy(m); m.uniforms = k.uniforms = u; return k; }

export class Sito {
  constructor(app) { this.app = app; this.f = new THREE.Frustum(); this.m = new THREE.Matrix4(); this.E = V(); this.okna = null; app.scene.onBeforeRender = (r, s, camera) => this.klatka(r, camera); }
  /** Klucze do ciecia bryl: `klucz` dzieli wedlug tego, z ktorych komor cos widac, a `ruch` wedlug tego, co rusza czescia. */
  dla(c) {
    if (this.dlaC?.c !== c) { const k = this.komory = c.zgodna && !c.M.hull ? new Komory(c) : null, nr = new Map(); this.dlaC = { c, klucz: k ? p => { const m = k.maska(p, p); let n = nr.get(m); if (n === undefined) nr.set(m, n = nr.size); return n; } : undefined, ruch: s => { const nr = new Map(); let was = [], n = 0; return (p, v) => { const M = s.move, i = 4 * v; if (M[i] === was[0] && M[i + 1] === was[1] && M[i + 2] === was[2] && M[i + 3] === was[3]) return n; was = [M[i], M[i + 1], M[i + 2], M[i + 3]]; const k = was.join(); n = nr.get(k); if (n === undefined) nr.set(k, n = nr.size); return n; }; } }; } return this.dlaC;
  }
  /** Nowa elektrownia: komory i pociety swiat. Wolane, gdy makieta i swiat juz stoja. */
  nowa(plant) {
    const { c } = plant, w = plant.world; this.plant = plant; this.world = w; this.U = plant.layout.unit; this.dla(c); this.okna = null; this.swiat = []; this.las = null; if (this.drzewa) this.drzewa.visible = false; if (w.kind !== 'land') return;
    this.swiat.push(new Pocieta(w.land, this.U, sektor(16, [60, 160, 420, 1200])), new Pocieta(w.plain, this.U, sektor(24, [1, 200, 500, 1000, 1700])));
    if (!w.las) return; const { g, list } = las(w, this.U); if (!this.drzewa) { this.drzewa = new THREE.Mesh(g, blizniak(w.wood.material)); this.drzewa.frustumCulled = false; this.drzewa.renderOrder = w.wood.renderOrder; w.root.add(this.drzewa); } else { this.drzewa.geometry.dispose(); this.drzewa.geometry = g; } many(this.drzewa, list.length); this.drzewa.visible = true; this.las = { list };
  }
  /** Gracz chodzi po calych, zamknietych budynkach; w makiecie na stole sciany sa przeciete, wiec zostaje samo kadrowanie. */
  _komory() { const k = this.komory, p = this.plant; return k && p.tryb && !k.zniszczone() ? k : null; }
  _okna(k) {
    if (k.ile !== k.c.otwory.length) k._otwory();
    const l = this.okna = [], S = this.plant.S, gdzie = k.gdzie(this.E); if (!gdzie) { this.okna = null; return; } const E = this.E, f = this.f, byly = new Set();
    const idz = (bit, P) => { (l[bit] ??= []).push(P); for (const d of k.drzwi) { if (!(d.bity & bit) || byly.has(d) || d.gdy && !d.gdy(S) || !f.intersectsBox(d.box) || !siega(P, d.lo, d.hi)) continue; const Q = [...P, ...stozek(E, d)]; byly.add(d); for (let b = 1; b < k.wszystkie; b <<= 1) if (d.bity & b && b !== bit) idz(b, Q); byly.delete(d); } }; idz(gdzie, []);
  }
  _widac(bity, lo, hi) { const l = this.okna; if (!l) return true; for (let b = 1; b <= bity; b <<= 1) if (bity & b && l[b]) for (const P of l[b]) if (siega(P, lo, hi)) return true; return false; }
  /** Czy kawalek makiety moze byc widoczny; pyta o to `Chunks.pick`. */
  widzi(q) { return !this.okna || this._widac(q.komory ??= this.komory.maska(q.lo, q.hi), q.lo, q.hi); }
  /** Przed kazdym obrazem sceny: gdzie jest oko, co z niego widac i ktore siatki swiata odpadaja w calosci. */
  klatka(renderer, camera) {
    const p = this.plant; if (!p?.c || this.world !== this.app.world) return; const { f, m, E } = this, w = this.world, wszystko = this.wyl || p.cold, oczy = camera.cameras?.length ? camera.cameras : [camera];
    m.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse).multiply(p.root.matrixWorld); f.setFromProjectionMatrix(m); E.set(0, 0, 0); for (const o of oczy) E.add(Q.setFromMatrixPosition(o.matrixWorld)); E.multiplyScalar(1 / oczy.length).applyMatrix4(shared.uInv.value);
    const k = wszystko ? null : this._komory(); if (k) this._okna(k); else this.okna = null; const dwor = !this.okna || !!this.okna[DWOR], warstwa = (o, v) => { if (o) o.layers.mask = v ? 1 : 0; };
    // Osobna warstwa, a nie `visible`: tym steruja juz swiat, spacer i stopnie telefonu.
    const wlas = w.sparse && !!this.las; for (const o of [w.sky, w.slope, w.pit, w.water, w.fence, w.lines, p.kinds[4], p.kinds[6]]) warstwa(o, dwor); w.town?.root.traverse(o => warstwa(o, dwor)); w.storm?.root.traverse(o => warstwa(o, dwor)); for (const o of w.las?.dal ?? []) warstwa(o, dwor && !wlas || wszystko); warstwa(w.wood, dwor && !wlas || wszystko);
    // Miasto wczytuje sie samo, pozniej niz reszta; tnie sie je przed pierwszym obrazem, zanim powstanie jego shader.
    if (w.town && this.swiat.length && !this.swiat.some(s => s.mesh === w.town.blocks)) this.swiat.push(new Pocieta(w.town.blocks, this.U, x => 8 + Math.max(-8, Math.min(7, Math.floor((x - TOWN[0]) / 90)))));
    this.swiata = 0; for (const s of this.swiat) this._wybierz(s.mesh, s.list, dwor, wszystko, 12); if (this.las) this._wybierz(this.drzewa, this.las.list, dwor && wlas || wszystko, wszystko, 3);
  }
  /** Ile trojkatow na oko zostaje nieruchomej makiecie: caly limit bez swiata, pomostow, czesci ruchomych i wnetrza chlodni. Mniej niz jedna szosta nie dostaje nigdy. */
  budzet(limit) { const p = this.plant, l = p.kawalki.reduce((n, q) => n + (q === p.chunks ? 0 : q.count ?? 0), 0); return Math.max(limit / 6, limit - this.swiata - l - (p.wieza ? 26000 : 0) - 10000); }
  _wybierz(mesh, list, tak, wszystko, krok) { mesh._multiDrawCount = 0; if (tak) for (const q of list) if (wszystko || this.f.intersectsBox(q.box) && this._widac(DWOR, q.lo, q.hi)) { put(mesh, q.at, q.n, krok); this.swiata += q.n; } mesh.layers.mask = mesh._multiDrawCount ? 1 : 0; }
}

// ---- Ruchome czesci --------------------------------------------------------------------------------------------

/** Kawalki czesci ruchomych: obrys tego, co sie kreci, obejmuje caly obrot, a obrys suwnicy i kasety jedzie za stanem modelu. */
export function obrotowe(list) {
  for (const q of list) {
    const [x, y, k] = q.ruch, { lo, hi } = q, kolo = (a, b, u, v) => { const r = Math.hypot(Math.max(Math.abs(lo[a] - u), Math.abs(hi[a] - u)), Math.max(Math.abs(lo[b] - v), Math.abs(hi[b] - v))); lo[a] = u - r; hi[a] = u + r; lo[b] = v - r; hi[b] = v + r; };
    if (k >= 0 && k < 0.5) kolo(1, 2, y, 0); else if (k >= 0.5 && k < 1.5 || k >= 2.5 && k < 3.5) kolo(0, 1, x, y); else if (k >= 3.5 && k < 4.5) kolo(0, 2, x, 0); q.box = new THREE.Box3(V(...lo), V(...hi)); if (k >= 1.5 && k < 3.5 || k >= 4.5) q.stad = [[...lo], [...hi], NaN, NaN, NaN];
  }
  return list;
}
export function przesun(list, S) {
  for (const q of list) {
    const b = q.stad; if (!b) continue; const k = q.ruch[2], s = Math.round(q.ruch[3]), jedzie = k >= 4.5, x = jedzie ? S[s] : 0, y = jedzie ? S[s + 1] : S[s], w = k >= 6.5 && k < 7.5 ? S[s + 3] : 0; q.zwiniety = jedzie && S[s + 2] < 0.5; if (b[2] === x && b[3] === y && b[4] === w) continue; b[2] = x; b[3] = y; b[4] = w;
    const [lo, hi] = b; q.lo[0] = lo[0] + x; q.hi[0] = hi[0] + x; if (k >= 6.5 && k < 7.5) { const c = y + (w - y) * lo[1], d = y + (w - y) * hi[1]; q.lo[1] = Math.min(c, d); q.hi[1] = Math.max(c, d); } else { q.lo[1] = lo[1] + y; q.hi[1] = hi[1] + y; } q.box.min.set(...q.lo); q.box.max.set(...q.hi); q.komory = undefined;
  }
}
