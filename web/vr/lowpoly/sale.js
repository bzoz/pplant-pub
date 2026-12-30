// Sale spaceru w stylu low-poly. Mapa swiatla z Blendera zostaje ta sama: platy i ich miejsca na mapie sa jak zwykle, a siatka laczy tylko co ktorys wierzcholek.
// Rura o 24 bokach dostaje osiem, kazda scianka bierze swiatlo ze swoich rogow, a plaska normalna liczy shader.
import * as THREE from 'three';
import { WSPOLNE_SALI, PLASKA, zmien } from './cienie.js';
import { kolumny, wybierz } from './boki.js';

/** Czy sala o tej mapie swiatla ma ten styl. Kazda buduje `Forma`, wiec kazda. */
export const jego = () => true;
/** 1: hala turbin, ktorej farby zna shader; 2: sale z farbami z `BARWY`. */
export const rodzaj = mapa => mapa.startsWith('maszynownia') ? 1 : 2;
export const stat = { bylo: 0, jest: 0, nieznane: new Set() };

// ---- Bryly -----------------------------------------------------------------------------------------------------

/** Od tylu metrow promienia okrag jest sciana albo posadzka, a nie maszyna; ma wtedy `BOKOW` bokow. */
const WIELKI = 9, BOKOW = 40;
const klucz = q => q.map(v => Math.round(v * 2e3)).join();
/** Ile bokow ma okrag o promieniu `r` metrow. */
const cel = (r, n) => r < 0.03 ? 6 : r < 0.22 && n >= 20 ? 12 : r < 0.42 ? 8 : r < 0.95 ? 10 : r < 2 ? 12 : r < WIELKI ? 16 : r < 900 ? 24 : r < 5000 ? 28 : BOKOW;
/** Od tej chwili ta `Forma` buduje oszczednie. */
export const nastaw = f => { f.styl = true; };
/** Zmienia sie tylko to, ktore wierzcholki lacza trojkaty, wiec uklad platow i suma mapy zostaja. */
export function podsluchaj(Forma) {
  const W = Forma.prototype, { oczka, kolo, walec, rura, slup, obrot, plat, gotowe } = W, moje = f => f.styl && f.k !== f.kosze.napisy && !f.pelne;
  W.wpust = -0.1; // Zebra kadluba wchodza w pokrywe glebiej, bo jej scianki leza blizej osi niz luk.
  W.oczka = function (at, rows, cols, r, c) {
    if (!moje(this)) return oczka.call(this, at, rows, cols, r, c); const P = this.k.P, p = (j, i) => { const v = 3 * at(j, i); return [P[v], P[v + 1], P[v + 2]]; }, dl = l => l.reduce((s, q, i) => i ? s + Math.hypot(...q.map((v, k) => v - l[i - 1][k])) : 0, 0), linia = (n, f) => Array.from({ length: n + 1 }, (_, i) => f(i)), naj = l => l.map(q => [dl(q), q]).sort((a, b) => b[0] - a[0])[0];
    const [O, w] = naj([...new Set([0, rows >> 1, rows])].map(j => linia(cols, i => p(j, i)))), [L, k] = naj([...new Set([0, cols >> 2, cols >> 1, 3 * cols >> 2])].map(i => linia(rows, j => p(j, i)))), R = O / 6.2832, petla = Math.hypot(...w[0].map((v, q) => v - w.at(-1)[q])) < 1e-4;
    let C; if (this.kol?.at(-1) === cols) C = [...this.kol]; else if (petla && cols > 6) { const boki = linia(cols - 1, i => Math.hypot(...w[i].map((v, q) => v - w[i + 1][q]))), rowny = Math.max(...boki) < 1.12 * Math.min(...boki), ile = this.boki ?? cel(R, cols); C = rowny ? kolumny(cols, ile) : wybierz(w, 360 / ile + 1); } else C = cols > 2 && !petla ? wybierz(w, L > 3 || O > 3 ? 23 : 31) : linia(cols, i => i);
    const Q = rows > 2 && !(petla && cols < 7) ? wybierz(k, R > 9 ? 12 : L > 4 ? 23 : 31) : linia(rows, i => i); if (C.at(-1) !== cols) C.push(cols); if (Q.at(-1) !== rows) Q.push(rows);
    if (!petla && cols >= 12 && C.length < cols) { const na = this.prosto ??= new Map(); for (const j of Q) for (let c = 0; c + 1 < C.length; c++) { const A = p(j, C[c]), B = p(j, C[c + 1]); for (let i = C[c] + 1; i < C[c + 1]; i++) { const t = (i - C[c]) / (C[c + 1] - C[c]); na.set(klucz(p(j, i)), A.map((v, e) => v + (B[e] - v) * t)); } } }
    stat.bylo += 2 * rows * cols; for (let j = 0; j + 1 < Q.length; j++) for (let i = 0; i + 1 < C.length; i++) this.czw(at(Q[j], C[i]), at(Q[j], C[i + 1]), at(Q[j + 1], C[i + 1]), at(Q[j + 1], C[i])); stat.jest += 2 * (Q.length - 1) * (C.length - 1);
  };
  const zBokami = (f, r, n, g) => { if (!moje(f) || f.boki) return g(); f.boki = cel(r * f.skala, n); try { return g(); } finally { f.boki = null; } };
  W.kolo = function (o, w, r, f, x = {}) { // Denko laczy te same wierzcholki, co bok, wiec nic zza niego nie wystaje.
    const n = x.n ?? 16; if (moje(this) && r * this.skala > WIELKI) { // Wielka posadzka wchodzi pod sciane. Plat zostaje ten sam, bo od niego zalezy mapa swiatla.
      const k = this.k, od = k.n, id = kolo.call(this, o, w, r, f, x), O = [...this.do(o)]; for (let v = od; v < k.n; v++) { const d = [0, 1, 2].map(e => k.P[3 * v + e] - O[e]); if (Math.hypot(...d) > 0.98 * r * this.skala) for (let e = 0; e < 3; e++) k.P[3 * v + e] += 0.02 * d[e]; } return id;
    }
    return zBokami(this, r, n, () => { const k = this.k, m = k.m, v = k.n, id = kolo.call(this, o, w, r, f, x); if (!moje(this) || x.r0 > 0 || k.n === v) return id; k.m = m; const C = kolumny(n, this.boki).slice(0, -1); for (let i = 1; i + 1 < C.length; i++) this.tri(v, v + C[i], v + C[i + 1]); return id; });
  };
  // Sciana obudowy, tor suwnicy i pasy na posadzce maja po tyle samo bokow i rogi w tych samych kierunkach, wiec pasuja do siebie takze tam, gdzie luk przerywaja drzwi.
  const wielki = (f, l, m, x) => {
    const [k0, k1] = x.kat ?? [0, 2 * Math.PI], a = k1 - k0, o = x.o ?? [0, 0, 0], pelny = Math.abs(a - 2 * Math.PI) < 1e-6, n = pelny ? 3 * BOKOW : Math.max(4, Math.ceil(3 * BOKOW * a / (2 * Math.PI))), S = 2 * Math.PI / BOKOW; if (l.length === 2 && l[0][0] === l[1][0] && x.na === -1) { const c = f.do(o); f.sciana ??= [c[0], c[2], l[0][0] * f.skala]; }
    if (pelny) return zBokami(f, 1e4, n, () => obrot.call(f, l, m, { ...x, n })); const na = new Map(); for (let q = Math.ceil(k0 / S + 1e-3); q * S < k1 - 1e-3; q++) na.set(Math.min(n - 1, Math.max(1, Math.round((q * S - k0) / a * n))), q * S);
    f.kol = [0, ...na.keys(), n]; f.v = function (p, N, u, v, g, c, A, B) { // Wezel schodzi na najblizszy rog.
      const w = na.get(Math.round(A * n)); if (w !== undefined) { const w0 = k0 + a * A, d = w - w0, C = Math.cos(d), s = Math.sin(d), ob = (x, z) => [x * C - z * s, x * s + z * C], [X, Z] = ob(p[0] - o[0], p[2] - o[2]); p = [X + o[0], p[1], Z + o[2]]; const [i, j] = ob(N[0], N[2]); N = [i, N[1], j]; if (Math.abs(N[1]) > 0.62) [u, v] = ob(u, v); else if (Math.abs(w0) > 1e-6) u *= w / w0; A = (w - k0) / a; }
      return W.v.call(this, p, N, u, v, g, c, A, B);
    }; try { return obrot.call(f, l, m, { ...x, n }); } finally { delete f.v; f.kol = null; }
  };
  // Bryla obrotowa ma wszedzie tyle samo bokow, bo inaczej miedzy jej pasami bylyby szpary. Obrecze wirnika maja ich wiecej: przez rzadkie wystawalyby lopatki.
  W.obrot = function (l, f, x = {}) { if (moje(this) && (x.os ?? 'y') === 'y' && this.skala * Math.max(...l.map(q => Math.abs(q[0]))) > WIELKI) return wielki(this, l, f, x); const R = Math.max(...l.map(q => Math.abs(q[0]))), n = x.n ?? 32, L = l.reduce((s, q, i) => i ? s + Math.hypot(q[0] - l[i - 1][0], q[1] - l[i - 1][1]) : 0, 0); return x.kat ? obrot.call(this, l, f, x) : zBokami(this, n > 40 && R > 0.55 && R < 2.2 && L < 0.7 ? 1e3 : R, n, () => obrot.call(this, l, f, x)); };
  W.walec = function (a, b, r, f, x = {}) { const R = Math.max(r, x.r1 ?? 0), tarcza = R > 0.4 && R < 2 && Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]) < 0.7 * R; return zBokami(this, tarcza ? 9 : R, x.n ?? 16, () => {
    const k = this.k, od = k.n, m = moje(this), id = walec.call(this, a, b, r, f, x); if (!m || x.kon?.length !== 0 || Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]) > 0.3 * r) return id;
    const s = 1 / Math.cos(Math.PI / Math.min(this.boki, x.n ?? 16)), n = (k.n - od) / 2; [a, b].forEach((o, j) => { const O = [...this.do(o)]; for (let v = od + j * n; v < od + (j + 1) * n; v++) for (let e = 0; e < 3; e++) k.P[3 * v + e] = O[e] + (k.P[3 * v + e] - O[e]) * s; }); return id; // Opaska obejmuje rogi rury, ktora moze byc obrocona o pol boku.
  }); };
  W.rura = function (p, r, f, x = {}) { return zBokami(this, r, x.n ?? 16, () => rura.call(this, p, r, f, x)); };
  // Graniastoslup ma denka z pelnego obrysu, wiec trojkaty zostaja, a punkty luku schodza na proste miedzy tymi, ktore zostawilaby powloka. Bez tego miedzy kadlubem a jego sciana czolowa jest szpara.
  W.slup = function (l, z0, z1, ...a) {
    const was = this.pelne, m = moje(this), k = this.k, od = k.n; this.pelne = true; try { slup.call(this, l, z0, z1, ...a); } finally { this.pelne = was; } if (!m || l.length < 12 || this.skala * Math.max(...l.flat().map(Math.abs)) > WIELKI) return;
    const n = l.length, d = (i, j) => Math.hypot(l[i][0] - l[j][0], l[i][1] - l[j][1]), C = wybierz(l.map(p => [...p, 0]), l.reduce((s, _, i) => s + d(i, (i + 1) % n), 0) > 3 ? 23 : 31, true), na = new Map();
    C.forEach((i, c) => { const j = c + 1 < C.length ? C[c + 1] : C[0] + n, A = l[i], B = l[j % n]; for (let q = i + 1; q < j; q++) { const p = l[q % n], t = d(i, q % n) / (d(i, q % n) + d(q % n, j % n)); for (const z of [z0, z1]) na.set(klucz([...this.do([p[0], p[1], z])]), [...this.do([A[0] + (B[0] - A[0]) * t, A[1] + (B[1] - A[1]) * t, z])]); } });
    for (let v = od; v < k.n; v++) { const q = na.get(klucz([k.P[3 * v], k.P[3 * v + 1], k.P[3 * v + 2]])); if (q) for (let e = 0; e < 3; e++) k.P[3 * v + e] = q[e]; }
  };
  // Miejsce na placie w metrach i jego rozmiar: z tego shader wie, jak daleko jest do krawedzi, spawu albo konca rury.
  W.plat = function (w, h, d) { const id = plat.call(this, w, h, d); if (this.styl && !this.stala) (this.rozmiar ??= [])[id] ??= [w * this.skala, h * this.skala]; return id; };
  W.gotowe = function (H) {
    const out = gotowe.call(this, H); if (this.styl) for (const [nazwa, { g }] of Object.entries(out)) { if (nazwa === 'napisy') continue; const k = this.kosze[nazwa], a = new Uint16Array(4 * k.n), I = g.index.array, m = v => Math.min(65535, Math.round(v * 1024));
      for (let v = 0; v < k.n; v++) { const r = this.rozmiar?.[k.C[v]]; if (r) a.set([m(k.K[2 * v] * r[0]), m(k.K[2 * v + 1] * r[1]), m(r[0]), m(r[1])], 4 * v); }
      for (let t = 0; t < I.length; t += 3) { const [p, q, r] = [I[t], I[t + 1], I[t + 2]]; if ([0, 1].every(e => k.K[2 * p + e] === k.K[2 * q + e] && k.K[2 * q + e] === k.K[2 * r + e])) for (const v of [p, q, r]) a[4 * v + 2] = a[4 * v + 3] = 0; } // Drobiazg, ktory bierze swiatlo z jednego punktu, nie ma swoich krawedzi.
      g.setAttribute('aBrzeg', new THREE.BufferAttribute(a, 4)); }
    return out;
  };
}
/** Sciana wielokata lezy w polowie boku blizej srodka niz luk. Wszystko, co przy niej stoi albo na niej wisi, przesuwa sie razem z nia. */
const strzalka = ([x, z, R], p) => { const a = p[0] - x, b = p[2] - z, r = Math.hypot(a, b); if (r < R - 1.1 || r > R + 1) return; const S = 2 * Math.PI / BOKOW, t = Math.atan2(b, a), d = t - Math.floor(t / S) * S - S / 2, w = Math.min(1, (r - R + 1.1) / 0.95), k = 1 - w * w * (3 - 2 * w) * R * (1 - Math.cos(S / 2) / Math.cos(d)) / r; p[0] = x + a * k; p[2] = z + b * k; };
/** Konczy bryle: przemalowuje ja, dosuwa do wielokatnej sciany i wyrzuca wierzcholki, ktorych nikt juz nie uzywa. `p`: sala, do ktorej nalezy. */
export function uprosc(f, p) {
  if (p.drzwi) for (const k of Object.values(f.kosze)) for (let i = 0; i < k.n; i++) k.T.set([0xa8, 0xb2, 0xb4], 4 * i); else if (rodzaj(p.mapa) === 2) przemaluj(f); const S = p.sciana ??= f.sciana ?? null; if (S) for (const q of [...f.zywe, ...f.lampy]) strzalka(S, q.p);
  for (const [nazwa, k] of Object.entries(f.kosze)) {
    if (nazwa !== 'napisy') {
      const na = new Int32Array(k.n).fill(-1); let n = 0; for (let t = 0; t < 3 * k.m; t++) na[k.I[t]] = 1;
      // Inne czesci, ktore stykaja sie z lukiem w opuszczonym wierzcholku, schodza na te sama prosta.
      if (f.prosto?.size) for (let v = 0; v < k.n; v++) if (na[v] > 0) { const q = f.prosto.get(klucz([k.P[3 * v], k.P[3 * v + 1], k.P[3 * v + 2]])); if (q) for (let e = 0; e < 3; e++) k.P[3 * v + e] = q[e]; }
      for (let v = 0; v < k.n; v++) if (na[v] > 0) { na[v] = n; if (n !== v) { for (const [a, s] of [['P', 3], ['N', 4], ['U', 2], ['K', 2], ['C', 1], ['T', 4], ['S', 4]]) for (let e = 0; e < s; e++) k[a][s * n + e] = k[a][s * v + e]; } n++; }
      for (let t = 0; t < 3 * k.m; t++) k.I[t] = na[k.I[t]]; k.n = n;
    }
    if (S) for (let v = 0; v < k.n; v++) strzalka(S, k.P.subarray(3 * v, 3 * v + 3));
  }
}

// ---- Farby -----------------------------------------------------------------------------------------------------

/** Farby sal z `wnetrza` i to, czym sa na rysunku 2D: [barwa, faktura]. Faktura 14 to lamperia, 15 blacha obudowy w arkuszach. */
const BARWY = {
  // Wspolne czesci: stal, zolte bariery, rdzawa miedz, ciemne szafy.
  0xa2a6a8: [0x82939f], 0x8a8c8c: [0x5d6a72], 0xd0d3d5: [0x9fa9b0], 0xbfc3c5: [0x74818f], 0xb87b4b: [0xb96a2c], 0x8d9192: [0x56616a], 0x8b9093: [0x56616a], 0xa8a59c: [0x7d796c], 0xdcdad2: [0x8e8979], 0x8d9396: [0x5a666e], 0x3a3f43: [0x30383c], 0x17191b: [0x14181b],
  0xe0a91c: [0xe6b024], 0xb0281e: [0xa8381f], 0x2f7a4a: [0x2f7d54], 0x2f5f8f: [0x2b68a6], 0xd9671c: [0xc05f24], 0xb9beb8: [0x5f6d6b], 0x9a7548: [0x86592f], 0xe9e6da: [0xcfc9b4], 0xaab0b1: [0x65727a], 0xb4babc: [0x6d7a82], 0x73797c: [0x525c63],
  // Korytarz.
  0x7f9aa8: [0x2b5b4c, 14], 0xdedacb: [0xa79f88], 0x8f7a5e: [0x6d6f64], 0xe2e0d6: [0xa39d8a],
  // Hala basenu.
  0x7f9fa6: [0x2b5b4c, 14], 0xdfe0d8: [0xa79f88], 0x7b8781: [0x56635e], 0x3b6f99: [0x2b68a6], 0x8ea3a9: [0x5e6b72], 0xd0cfc4: [0x3e4a48], 0xe3e4df: [0xa29c8b], 0xb9bfc1: [0x8593a0], 0x747e81: [0x4d5a63], 0x8d9698: [0x6f8794], 0x99a4a8: [0x9fb0ba], 0x7d8587: [0x5a6a74],
  // Obudowa: ciemne blachy z siatka spoin, komory z betonu, zielony pas przy podlodze.
  0xdedbcd: [0x6f7974, 15], 0xb4bfb6: [0x466a5e, 15], 0xd8d8d0: [0x9d957d], 0x7f9f90: [0x2b5b4c, 14], 0x4d5f57: [0x2c3b36], 0x59645e: [0x3a4743], 0xb3af9f: [0x4a5552], 0x8a918a: [0x4f5a57], 0xb7b7ae: [0x6f6b5e], 0x93a59b: [0x48524e], 0x7c8a84: [0x4b5551], 0xa7a79a: [0x6b685c], 0x979b94: [0x565d59], 0x828c8d: [0x566066],
  0xc6cbcd: [0x8494a2], 0xc4c9cc: [0x98a4ad], 0x33363a: [0x23282c], 0xc3c8ca: [0x7d8c98], 0xd0a636: [0xe2b02e], 0xe4e4de: [0x8e8979], 0x8b969a: [0x56636a], 0x7f8f88: [0x4a5a55], 0x4f7f9c: [0x3078ac], 0xd8d3c0: [0x3c6f58], 0x9ea3a6: [0x74828f], 0xeceee8: [0x8d8a7e], 0xb4bdc1: [0x5d6a74], 0x66747a: [0x4a565d], 0xd8d9d3: [0x8e8979],
};
/** Przemalowuje siatki sali. Lampy i to, co swieci samo, zostaja. */
function przemaluj(f) {
  const znane = new Map(); for (const [n, k] of Object.entries(f.kosze)) if (n !== 'napisy' && n !== 'szklo') for (let i = 0; i < k.n; i++) {
    const t = 4 * i; if (k.T[t + 3] > 0 || k.S[t] > 15) continue; const c = (k.T[t] << 16) + (k.T[t + 1] << 8) + k.T[t + 2]; let q = znane.get(c);
    if (!q) { const w = BARWY[c]; if (w) q = [w[0] >> 16, w[0] >> 8 & 255, w[0] & 255, w[1]]; else { const [r, g, b] = [c >> 16, c >> 8 & 255, c & 255], l = 0.3 * r + 0.55 * g + 0.15 * b, m = l > 150 ? 0.62 : 0.8; q = [r, g, b].map(v => Math.round((l + (v - l) * 0.86) * m)); stat.nieznane.add(c.toString(16)); } znane.set(c, q); }
    k.T[t] = q[0]; k.T[t + 1] = q[1]; k.T[t + 2] = q[2]; if (q[3] !== undefined) k.S[t] = q[3];
  }
}

// ---- Wyglad ----------------------------------------------------------------------------------------------------

export const vert = VERT => zmien(VERT, [['attribute vec2 aUv, aMapa;', 'attribute vec4 aBrzeg; varying vec4 vB; attribute vec2 aUv, aMapa;'], ['vUv = aUv;', 'vB = aBrzeg / 1024.; vUv = aUv;']]);
const FARBY = /* glsl */`
uniform float uStyl; varying vec4 vB;
// Mapa swiatla zna gladka bryle: scianka jest od niej jasniejsza albo ciemniejsza zaleznie od tego, jak bardzo patrzy w gore.
// Do tego boki zwrocone w rozne strony dostaja rozna jasnosc, zeby rura i zbiornik mialy widoczne scianki takze w swietle rozproszonym; proste sciany sali tylko troche.
float scianka(vec3 n, vec3 g) { const vec3 k = vec3(.30, .86, .41); vec3 a = abs(n); float w = mix(.70, .14, step(.999, max(a.x, max(a.y, a.z)))), d = dot(n, vec3(.66, .30, -.69)); return clamp((.72 + .46 * dot(n, k)) / max(.72 + .46 * dot(g, k), .30), .5, 1.6) * (1. + w * max(d, .55 * d)) * (1. + .22 * w * sin(dot(n, vec3(11., 6., 14.)))); }
/** Swiatlo sali: cien jest chlodny i zostaje cieniem, ale widac w nim barwe, a plama pod lampa jest ciepla i nie bieleje. \`j\`: ile razy jasniej niz srednio w tej sali. */
vec3 nastroj(vec3 E, float j) { return E * mix(vec3(.88, .99, 1.03), vec3(1.10, 1.02, .87), smoothstep(.35, 1.7, j)) * min(2.1 * pow(max(j, .001), -.25), 3.6); }
/** Farba oswietlona z bliska dochodzi najwyzej do 85% bieli, zeby poswiata byla tylko wokol lamp. */
float przygas(float m) { return m < .42 ? 1. : (.42 + .43 * (1. - exp((.42 - m) / .43))) / m; }
/** Farby z rysunku sa nasycone, a mapa swiatla z odbiciami od scian troche je gasi. Zolc i czerwien sa juz pelne, wiec zostaja, bo inaczej zolc robi sie pomaranczowa. */
vec3 zywo(vec3 c) { float g = max(c.r, max(c.g, c.b)), n = 1. - min(c.r, min(c.g, c.b)) / max(g, .001); return max(mix(vec3(dot(c, vec3(.3, .55, .15))), c, mix(1.36, 1., n * n)) * 1.10, 0.); }
float plamH(vec2 c) { return kprog((knoise(c * .42) * .6 + knoise(c * 1.1 + 40.) * .4) * 5. + .5) / 5.; }
float zaciekH(vec2 c) { return .6 * ktnij(.66, knoise(c * vec2(3.2, .33))) + .4 * ktnij(.74, knoise(c * vec2(7.1, .21) + 9.)); }
/** Ile metrow stad do krawedzi blachy, spawu albo konca rury. */
float dokraju() { return min(vB.z, vB.w) < .03 ? 9. : min(min(vB.x, vB.z - vB.x), min(vB.y, vB.w - vB.y)); }
/** Rdza zaczyna sie na krawedzi i wchodzi na blache najwyzej na kilka centymetrow, a i to tylko miejscami. \`e\`: ile stad do krawedzi, \`s\`: szerokosc punktu ekranu, \`ile\`: 0..1. */
vec3 rdzaH(vec3 col, vec2 c, float e, float s, float ile, inout float rough, inout float metal) {
  float w = clamp(.16 * min(vB.z, vB.w), .012, .065); if (ile <= 0. || e > w || s > w) return col;
  float v = knoise(c * .8 + 3.) * .7 + knoise(c * 5.7 + 7.3) * .5 - .55 * e / w, k = ktnij(1.03 - .30 * ile, v) * smoothstep(w * .6, w * .15, s); metal *= 1. - k; rough = mix(rough, .95, k);
  return mix(col, klin(mix(vec3(.33, .19, .12), vec3(.46, .265, .15), ktnij(1.10 - .30 * ile, v))), k);
}
/** Farba hali turbin z 2D: \`c\` to miejsce na scianie w metrach, \`y\` wysokosc nad podloga, \`up\` dokad patrzy sciana, \`s\` bok piksela. \`r\` mowi, jak chetnie to rdzewieje, a \`e\`, ile stad do krawedzi. */
vec3 farbaH(vec3 col, int tex, vec2 c, float s, float y, float up, vec2 uv, inout float rough, inout float metal, inout float mokro, inout float r, inout float e) {
  float n = plamH(c), zc = zaciekH(c), kn = kfbm2(c * .40 + 11.), ka = ktnij(.60, kn) * (.6 + .4 * ktnij(.66, kn)), l = dot(col, vec3(.3, .55, .15)), sat = (max(col.r, max(col.g, col.b)) - min(col.r, min(col.g, col.b))) / max(max(col.r, max(col.g, col.b)), .01); bool pion = abs(up) < .5; vec2 g;
  if (tex == 9) {
    if (up < -.5) { col = klin(vec3(.29, .335, .325)) * (.80 + .30 * n) * (mod(c.x, .6) < .06 ? .7 : 1.); }
    else { float x = mod(c.x, .40), z = abs(mod(y, 2.4) - 1.2); col = y < 7.95 && y > -.5 ? klin(vec3(.50, .49, .44)) : klin(vec3(.15, .32, .29)); col *= (x < .07 ? .72 : x < .16 ? 1.14 : 1.) * (.78 + .36 * n) * (1. - .14 * zc); if (z > 1.175) col *= .68; e = min(e, 1.175 - z); r = .45; }
    rough = .8;
  } else if (tex == 1) { float w = y > -.2 ? y : y + 8.; col = w > -.2 ? (w < 1.42 ? klin(vec3(.165, .35, .295)) : w < 1.52 ? klin(vec3(.08, .13, .125)) : klin(vec3(.52, .505, .44))) : klin(vec3(.47, .465, .42)); col *= (.76 + .42 * n) * (1. - .16 * zc); rough = .9; }
  else if (tex == 4 || tex == 3 || tex == 10) { // Posadzka: duze plyty, wytarcia i kaluze.
    g = mod(c, 3.); col = klin(vec3(.40, .415, .395)) * (.70 + .50 * n); if (min(g.x, g.y) < max(.035, s)) col *= s < .1 ? .66 : .85; mokro = ka; col *= 1. - .34 * mokro; rough = mix(.62, .08, mokro);
  } else if (tex == 2) { g = mod(c, vec2(4.8, 2.4)); col = klin(vec3(.47, .455, .41)) * (.70 + .50 * n); if (min(g.x, g.y) < max(.03, s)) col *= s < .1 ? .74 : .88; if (pion) col *= 1. - .16 * zaciekH(c); rough = .92; if (up > .5) { mokro = ka; col *= 1. - .34 * mokro; rough = mix(.8, .08, mokro); } }
  else if (tex == 7) { float z = mod(uv.y, 2.4); col = klin(vec3(.52, .565, .585)) * (.76 + .36 * n); if (z < .05) col *= .62; metal = .45; rough = .5; e = min(e, abs(z - .05)); r = .55; }
  else if (tex == 5 || tex == 13) { col = klin(vec3(.27, .29, .30)) * (.84 + .24 * n); if (s < .02) col *= .86 + .28 * step(.5, fract((c.x + c.y) * 8.)) * step(.5, fract((c.x - c.y) * 8.)); metal = .3; rough = .55; r = .8; }
  else if (metal > .7) { col = klin(vec3(.56, .60, .62)) * (.70 + .36 * n); metal = .45; rough = .38; r = .35; }
  else if (sat > .42) { col *= .74 + .34 * n; if (col.g > .45 * col.r && col.b < .2 * col.r) col.g = max(col.g, .58 * col.r); /* zolc suwnicy i barierek */ r = up > .9 && abs(y) < .06 ? 0. : .6; rough = max(rough, .5); } // Pasy malowane na posadzce nie rdzewieja.
  else if (l > .28) { col = mix(col, vec3(l), .72) * vec3(.95, 1., .98) * (.54 + .32 * n); r = .6; rough = max(rough, .5); } // Kremowe kadluby sa na rysunku szare.
  else { col = mix(col, klin(vec3(.27, .32, .345)), tex == 0 && l > .05 ? .65 : .0) * (tex == 0 ? .80 + .34 * n : .52 + .28 * n); r = tex == 0 ? .7 : 0.; rough = max(rough, .5); }
  return col;
}
/** Farba pozostalych sal: barwe daje siatka (\`BARWY\`), a tu dochodza spokojne plamy, spoiny i zacieki. */
vec3 farbaS(vec3 col, int tex, vec2 c, float s, float y, float up, vec2 uv, inout float rough, inout float metal, inout float mokro, inout float r, inout float e) {
  if (tex == 15) c = uv; float n = plamH(c); bool pion = abs(up) < .5; float z = pion ? zaciekH(c) : 0.; vec2 g, k;
  if (tex == 1) { col *= (.76 + .44 * n) * (1. - .16 * z); rough = .9; }
  else if (tex == 14) { col *= (.82 + .36 * n) * (1. - .16 * z); rough = .55; }
  else if (tex == 15) { k = floor(c / 1.55); g = c - k * 1.55; col *= (.80 + .30 * n) * (.92 + .16 * khash(k + 3.)) * (1. - .16 * z); if (min(g.x, g.y) < max(.02, s)) col *= s < .1 ? .70 : .88; e = min(min(g.x, 1.55 - g.x), min(g.y, 1.55 - g.y)); r = .5; rough = .6; metal = 0.; }
  else if (tex == 4) { g = mod(c, 3.); col *= .76 + .44 * n; if (min(g.x, g.y) < max(.025, s)) col *= s < .1 ? .72 : .88; rough = .24 + .30 * ktnij(.52, kfbm2(c * .5)); }
  else if (tex == 10) { k = floor(c / .6); g = c - k * .6; col *= mix(1., mod(k.x + k.y, 2.) < .5 ? 1.10 : .86, smoothstep(.3, .1, s)) * (.80 + .36 * n); rough = .3; }
  else if (tex == 3 || tex == 11) { k = floor(c / .3); g = c - k * .3; col *= (.84 + .22 * n) * mix(1., .94 + .12 * khash(k), smoothstep(.15, .05, s)) * (1. - .10 * z); if (min(g.x, g.y) < max(.014, s)) col *= mix(1., .76, smoothstep(.06, .015, s)); }
  else if (tex == 2) { g = mod(c, vec2(4.8, 2.4)); col *= (.74 + .48 * n) * (1. - .18 * z); if (min(g.x, g.y) < max(.028, s)) col *= s < .1 ? .74 : .88; rough = .92; }
  else if (tex == 9) { float x = mod(c.x, .40); col *= .80 + .34 * n; if (pion || up < -.5) col *= x < .07 ? .72 : x < .16 ? 1.14 : 1.; r = .4; rough = .8; }
  else if (tex == 5 || tex == 13) { col *= .84 + .26 * n; if (s < .02) col *= .86 + .28 * step(.5, fract((c.x + c.y) * 8.)) * step(.5, fract((c.x - c.y) * 8.)); metal = .3; rough = .55; r = .6; }
  else if (tex == 7) { float q = mod(uv.y, 2.4); col *= .80 + .34 * n; if (q < .05) col *= .62; metal = .45; rough = .5; e = min(e, abs(q - .05)); r = .4; }
  else if (metal > .5) { col *= .76 + .36 * n; metal = .4; rough = clamp(rough, .3, .5); r = .3; }
  else { col *= (.80 + .34 * n) * (1. - .10 * z); r = up > .9 && abs(y) < .06 || dot(col, vec3(.3, .55, .15)) < .035 ? 0. : .5; rough = max(rough, .45); } // Guma, tworzywo i czarne listwy nie rdzewieja.
  return col;
}
// Para jest jasna i rzadsza niz w zwyklym wygladzie: druga strone sali widac przez nia takze wtedy, gdy rura peknie.
float mglaH(float g, vec3 p) { float n = knoise(vec2(p.x + p.z, p.y * 1.7) * .22 + vec2(uCzas * .05, -uCzas * .03)) * .6 + knoise(vec2(p.x - p.z, p.y * 1.7) * .55 - uCzas * .06) * .4; return exp(-g * (.40 + .36 * kstopnie(n, 6.))); }`;
const SRODEK = /* glsl */`
  float mokro = 0., rdz = 0., kraj = dokraju();
#ifndef NAPISY
  vec3 Gg = Ng; { vec3 e = plasko(vP - vOko); if (!any(isnan(e))) Ng = N = e; if (dot(Gg, Ng) < 0.) Gg = -Gg; }
  vec3 a_ = abs(Gg); bool skos = max(a_.x, max(a_.y, a_.z)) < .985;
#ifdef RUCHOME
  vec2 q_ = vUv;
#else
  vec2 q_ = skos ? vUv : a_.y > .9 ? vP.xz : a_.x > .9 ? vP.zy : vP.xy;
#endif
  float s_ = kbok(fwidth(vUv), .004); vec2 c_ = q_;
#endif
`;
const wytnij = (s, a, b, na) => { const i = s.indexOf(a), j = s.indexOf(b, i); if (i < 0 || j < 0) throw new Error('hala: w shaderze brak ' + a.slice(0, 50)); return s.slice(0, i) + na + s.slice(j); };
let gotowy = null;
/** Ten sam shader sali, tylko z plaska normalna i farba z 2D. Napisy i szklo sie nie zmieniaja. */
export function frag(FRAG) {
  if (gotowy) return gotowy; const i = FRAG.indexOf('void main() {'); let b = FRAG.slice(i);
  b = zmien(b, [['vec3 N = Ng;', 'vec3 N = Ng;' + SRODEK]]);
  b = wytnij(b, '  vec4 d = texture(uFakt', '#endif\n#ifndef PROSTE\n  if (brud', /* glsl */`
#ifdef KRATA
  if (tex == 13) kryje = texture(uFakt, vec3(vUv / KAFEL[13], 13.)).g;
#endif
  if (grupa == 0) {
    col = uStyl < 1.5 ? farbaH(col, tex, c_, s_, vP.y, Ng.y, vUv, rough, metal, mokro, rdz, kraj) : farbaS(col, tex, c_, s_, vP.y, Ng.y, vUv, rough, metal, mokro, rdz, kraj);
#ifdef BASEN
    if (vP.y < uLustro.x && vP.x > uBrzegi.x && vP.x < uBrzegi.z && vP.z > uBrzegi.y && vP.z < uBrzegi.w) rdz = 0.; // Pod woda jest sama stal nierdzewna.
#endif
    col = rdzaH(zywo(col), c_, kraj, s_, rdz, rough, metal);
    if (uMgla.w > 0.) rough = max(rough, min(.55, uMgla.w * 14.)); // W parze kaluze nie odbijaja ostro okien.
  }
`);
  b = wytnij(b, '#ifndef PROSTE\n  if (brud', '#ifdef SKUTKI\n  if (uMokro', '');
  b = wytnij(b, '  // Swiatlo z mapy nie zna', '#endif', '\n#ifndef NAPISY\n  E *= scianka(Ng, Gg);\n#endif\n');
  b = zmien(b, [['float nv = max(dot(N, V), .02)', /* glsl */`
#ifndef NAPISY
  E = nastroj(E, dot(E, vec3(.3, .5, .2)) / max(uSred, .02)); 
#ifdef BASEN
  if (vP.y > uLustro.x) // Pod woda swiatlo gasi sama woda.
#endif
  { vec3 m = col * E; E *= przygas(max(m.r, max(m.g, m.b))); }
#endif
  float nv = max(dot(N, V), .02)`], ['else if (grupa < 7) o += vBarwa.rgb', 'else if (grupa < 7) o += (min(vBarwa.r, vBarwa.b) > .6 ? vec3(1.2, .92, .52) : vec3(1.)) * vBarwa.rgb'], ['if (uMgla.w > 0.) o = mix(uMgla.rgb * ', 'if (uMgla.w > 0.) o = mix(uMgla.rgb * vec3(1.22, 1.34, 1.30) * '],
    // Blask fal na dnie basenu i mgla skladaja sie z trojkatow, tak jak plamy farby.
    ['o *= 1. + .16 * ka * exp(-h * .35);', 'ka = knoise(vP.xz * .95 + vP.y * .4 + vec2(uCzas * .11, -uCzas * .08)) + knoise(vP.xz * 1.4 - vP.y * .3 - vec2(uCzas * .07, uCzas * .12) + 9.); o *= 1. + .62 * (kstopnie(ka * .5, 5.) - .5) * exp(-h * .16);'], ['exp(-dal * uMgla.w));', 'MGLA);']]);
  return gotowy = FRAG.slice(0, i) + WSPOLNE_SALI + PLASKA + FARBY + '\n#ifdef NAPISY\n#define MGLA exp(-dal * uMgla.w * .58)\n#else\n#define MGLA mglaH(dal * uMgla.w, vP)\n#endif\n' + b;
}

/** Tafla basenu z plaskich trojkatow, ktore powoli sie kolysza; przy scianach jasna kreska. Spod niej przeswituja regaly. */
export const lustro = FINISH => /* glsl */`uniform samplerCube uOdbicie; uniform vec3 uPudA, uPudB, uPudC, uBasen, uLampy, uDzien, uAwaria; uniform vec4 uBrzegi; uniform float uCzas, uOdb, uSred; varying vec3 vP, vOko;
${WSPOLNE_SALI}
// Wezel siatki trojkatow: miejsce w metrach i wysokosc fali.
vec3 wezel(vec2 k) { float a = khash(k), b = khash(k + 17.); return vec3((k - (k.x + k.y) * .2113249) * 1.15, sin(uCzas * (.45 + .5 * b) + 6.2832 * a) * .6 + .4 * sin(uCzas * .37 + dot(k, vec2(.7, 1.1)))); }
void main() {
  vec2 p = vP.xz / 1.15, q = p + (p.x + p.y) * .3660254, i = floor(q), f = q - i; vec3 A = wezel(i), B = wezel(i + (f.x > f.y ? vec2(1., 0.) : vec2(0., 1.))), C = wezel(i + 1.), V = normalize(vOko - vP);
  vec2 u = B.xy - A.xy, v = C.xy - A.xy, h = .055 * vec2(B.z - A.z, C.z - A.z), g = vec2(h.x * v.y - h.y * u.y, h.y * u.x - h.x * v.x) / (u.x * v.y - u.y * v.x); vec3 N = normalize(vec3(-g.x, 1., -g.y)); if (V.y < 0.) N = -N;
  vec3 R = reflect(-V, N), t = max((uPudA - vP) / R, (uPudB - vP) / R), D = vP + R * min(min(t.x, t.y), t.z) - uPudC; float F = .02 + .98 * pow(1. - max(abs(dot(N, V)), .02), 5.), k = clamp(.5 + .30 * (A.z + B.z + C.z) / 1.5 + 2.2 * g.x - 1.4 * g.y, 0., 1.);
  vec3 S = textureLod(uOdbicie, D, 2.5).rgb * uOdb, jasno = uLampy * vec3(.92, 1., 1.) * uSred + uDzien * .25 + uAwaria * .2 + uBasen * .25, woda = mix(klin(vec3(.03, .16, .31)), klin(vec3(.13, .52, .76)), k) * jasno * 1.4; float a = mix(.52, .34, k); F = min(F, .5);
  vec2 b = min(vP.xz - uBrzegi.xy, uBrzegi.zw - vP.xz); float e = min(b.x, b.y), w = b.x < b.y ? vP.z : vP.x, l = .035 + .07 * knoise(vec2(w * 1.3 + uCzas * .25, 3.)), kr = 1. - ktnij(l, e); woda = mix(woda, klin(vec3(.52, .80, .86)) * jasno * 1.4, kr); a = mix(a, .88, kr); F *= 1. - .7 * kr;
  float K = a + F - a * F; gl_FragColor = vec4(mix(woda, S, F / max(K, .01)), K);
  ${FINISH}
}`;
