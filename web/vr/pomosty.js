// Z czego sklada sie to, po czym chodzi sie w srodku modelu: pomosty, schody, drabiny, barierki, przejscia przez sciany, tabliczki, wskazniki i mury,
// od ktorych gracz sie odbija. Gdzie co stoi, mowi `uklad.js`. Powstaje dopiero przy pierwszym wejsciu, a z zewnatrz tego nie widac.
// Jednostki sa z rysunku; na metry przelicza je dopiero spacer (`wnetrza/model.js`).
import { ShapeUtils, Vector2 } from 'three';
import { Solid, GROUP as G, TEX, paint } from './solid.js';
import { C, rail } from './parts.js';

/** Polowa szerokosci przejscia i jego wysokosc, grubosc kraty i szerokosc przerwy w barierce przy drabinie. */
export const POL = 18, WYS = 46, GR = 4, LUKA = 24;
const PRZOD = 26, BIEG = 95, SPOCZNIK = 32, TOR = 24, ODSTEP = 3; export const clamp = (v, a, b) => Math.min(b, Math.max(a, v)); export const od = (a, b) => a < b ? [a, b] : [b, a];
export const KRATA = paint(0x76828d, { rough: 0.6, metal: 0.25, tex: TEX.floor, scale: 1.6 }), SPOD = paint(0x4d5963, { rough: 0.6, metal: 0.3 }), BELKA = paint(0x55646a, { rough: 0.55, metal: 0.3 }), STOPIEN = paint(0x8b97a1, { rough: 0.55, metal: 0.25 }), OSCIEZNICA = paint(0x35597f, { rough: 0.45, metal: 0.2 }), PASY = paint(0xe9b11c, { rough: 0.5 }), DRZWI = paint(0x2f6f9f, { rough: 0.45, metal: 0.2 });

/** Miejsce na schody w budynku ze stropami: przy przedniej scianie, w koncu dalszym od bramy. Strop ma tam otwor. */
export function szyb(c, h) {
  const D = h.D - c.T - 11, L = 2 * SPOCZNIK + BIEG, brama = h.kind === 'hall' ? 0.8 : 0.16, lewo = brama > 0.5, x = lewo ? h.x0 + c.T + 8 : h.x1 - c.T - 8, k = lewo ? 1 : -1;
  if (h.x1 - h.x0 < L + 140 || D < 2 * TOR + PRZOD + 60) return null; const [x0, x1] = od(x + k * SPOCZNIK, x + k * L); return { x, kier: k, z1: D, z0: D - 2 * TOR - ODSTEP, x0, x1 };
}

/** Prostokaty [{x0, x1, z0, z1}] bez prostokata `d`. */
export const bez = (l, d) => l.flatMap(r => { if (d.x1 <= r.x0 || d.x0 >= r.x1 || d.z1 <= r.z0 || d.z0 >= r.z1) return [r]; const a = Math.max(r.z0, d.z0), b = Math.min(r.z1, d.z1); return [{ ...r, z1: a }, { ...r, z0: b }, { ...r, z0: a, z1: b, x1: d.x0 }, { ...r, z0: a, z1: b, x0: d.x1 }].filter(q => q.x1 - q.x0 > 0.5 && q.z1 - q.z0 > 0.5); });
/** Prostopadloscian bez drugiego: do szesciu kawalkow. */
const wytnij = (b, d) => {
  const o = {}; for (const k of ['x', 'y', 'z']) { o[k] = [Math.max(b[k + 0], d[k + 0]), Math.min(b[k + 1], d[k + 1])]; if (o[k][1] - o[k][0] < 0.01) return [b]; }
  const l = []; let q = b; for (const k of ['x', 'z', 'y']) { l.push({ ...q, [k + 1]: o[k][0] }, { ...q, [k + 0]: o[k][1] }); q = { ...q, [k + 0]: o[k][0], [k + 1]: o[k][1] }; } return l.filter(e => e.x1 - e.x0 > 0.3 && e.y1 - e.y0 > 0.3 && e.z1 - e.z0 > 0.3);
};
/** Obrys prostokata przycietego do kola (`kolo`) albo z wycietym kolem (`poza`). */
function obrys(r, { kolo, poza } = {}) {
  let l = [[r.x0, r.z0], [r.x1, r.z0], [r.x1, r.z1], [r.x0, r.z1]];
  if (kolo) { l = Array.from({ length: 72 }, (_, k) => [kolo.x + kolo.r * Math.cos(k * Math.PI / 36), kolo.r * Math.sin(k * Math.PI / 36)]); for (const [i, v, s] of [[0, r.x0, 1], [0, r.x1, -1], [1, r.z0, 1], [1, r.z1, -1]]) { const n = []; l.forEach((p, k) => { const q = l[(k + 1) % l.length], a = (p[i] - v) * s, b = (q[i] - v) * s; if (a >= 0) n.push(p); if (a * b < 0) n.push(p.map((e, j) => e + (q[j] - e) * a / (a - b))); }); l = n; } }
  else if (poza) { const lewo = (r.x0 + r.x1) / 2 < poza.x, dal = lewo ? r.x0 : r.x1, blisko = lewo ? r.x1 : r.x0, luk = Array.from({ length: 13 }, (_, k) => { const z = r.z0 + (r.z1 - r.z0) * k / 12, x = Math.abs(z) < poza.r ? poza.x + (lewo ? -1 : 1) * Math.sqrt(poza.r ** 2 - z * z) : blisko; return [lewo ? Math.min(x, blisko) : Math.max(x, blisko), z]; }); l = [[dal, r.z0], ...luk, [dal, r.z1]]; }
  return l.filter((p, k) => { const q = l[(k + 1) % l.length]; return Math.hypot(p[0] - q[0], p[1] - q[1]) > 0.05; });
}

export class Budowa {
  constructor(c) { this.c = c; this.s = new Solid(); this.k = { s: this.s, H: c.H }; this.podlogi = []; this.mury = []; this.sciany = []; this.dziury = []; this.miejsca = []; this.tablice = []; this.wejscia = []; this.strefy = []; this.drabiny = []; this.pulpity = []; }
  /**
   * Wnetrze, ktore jest `q` razy wieksze niz na rysunku: wszystko, co powstanie w `f`, ma prawdziwe miary, a zapisuje sie w ukladzie rysunku ze znacznikiem `skala`.
   */
  wSkali(q, f) {
    const { s } = this, l = ['podlogi', 'mury', 'miejsca', 'tablice', 'wejscia', 'drabiny', 'pulpity'], ile = l.map(n => this[n].length), P = Object.getPrototypeOf(s); s.vertex = (p, ...r) => P.vertex.call(s, [p[0] / q, p[1] / q, p[2] / q], ...r); s._p = i => P._p.call(s, i).map(v => v * q); try { f(); } finally { delete s.vertex; delete s._p; }
    l.forEach((n, j) => { for (const o of this[n].slice(ile[j])) { for (const e of ['x', 'y', 'z', 'x0', 'x1', 'y0', 'y1', 'z0', 'z1', 'r', 'w', 'h', 'hx', 'hz', 'dy', 'pol']) if (typeof o[e] === 'number') o[e] /= q; for (const e of ['kolo', 'poza']) if (o[e]) o[e] = { x: o[e].x / q, r: o[e].r / q }; o.skala = q; } });
  }
  mur(x0, x1, y0, y1, z0, z1, o) { this.mury.push({ x: (x0 + x1) / 2, z: (z0 + z1) / 2, hx: (x1 - x0) / 2, hz: (z1 - z0) / 2, c: 1, s: 0, y0, y1, ...o }); }
  /** Sciana z przejsciami: dziury wycina na koniec `gotowe`. */
  sciana(x0, x1, y0, y1, z0, z1) { this.sciany.push({ x0, x1, y0, y1, z0, z1 }); }
  /** Pomost z prostokatow `l` na wysokosci `y`: krata, a pod nia belki. */
  pomost(l, y, o = {}) {
    const { s } = this; for (const r of l) {
      const p = obrys(r, o); if (p.length < 3) continue; this.podlogi.push({ ...r, y, kolo: o.kolo, poza: o.poza, gdy: o.gdy }); if (o.bezBryly) continue;
      s.one(() => { const t = ShapeUtils.triangulateShape(p.map(q => new Vector2(...q)), []); for (const [h, n, f] of [[y, 1, KRATA], [y - GR, -1, SPOD]]) { const b = s.n; for (const q of p) s.vertex([q[0], h, q[1]], [0, n, 0], q[0], q[1], f); for (const e of t) s.face(b + e[0], b + e[1], b + e[2]); }
        p.forEach((a, k) => { const b = p[(k + 1) % p.length], L = Math.hypot(b[0] - a[0], b[1] - a[1]), n = [(b[1] - a[1]) / L, 0, (a[0] - b[0]) / L], m = p.reduce((q, e) => [q[0] + e[0] / p.length, q[1] + e[1] / p.length], [0, 0]), e = n[0] * (a[0] - m[0]) + n[2] * (a[1] - m[1]) < 0 ? -1 : 1; s.sheet([a[0], y - GR, a[1]], [b[0] - a[0], 0, b[1] - a[1]], [0, GR, 0], n.map(v => v * e), PASY); }); });
      // Belki leza pod krata wzdluz krotszego boku.
      const X = p.map(q => q[0]), Z = p.map(q => q[1]), [x0, x1, z0, z1] = [Math.min(...X), Math.max(...X), Math.min(...Z), Math.max(...Z)], wzdluz = x1 - x0 > z1 - z0, n = Math.max(1, Math.round((wzdluz ? x1 - x0 : z1 - z0) / 90)), H = o.belka ?? 9;
      for (let k = 0; k <= n; k++) { const t = clamp(k / n, 0, 1), v = wzdluz ? clamp(x0 + (x1 - x0) * t, x0 + 4, x1 - 4) : clamp(z0 + (z1 - z0) * t, z0 + 4, z1 - 4), g = this._ciecie(p, wzdluz ? 0 : 1, v); if (g && g[1] - g[0] > 8) wzdluz ? s.box([v - 2.5, y - GR - H, g[0] + 1], [v + 2.5, y - GR, g[1] - 1], BELKA) : s.box([g[0] + 1, y - GR - H, v - 2.5], [g[1] - 1, y - GR, v + 2.5], BELKA); }
    }
  }
  /** Odcinek obrysu na prostej, na ktorej wspolrzedna `i` jest rowna `v`. */
  _ciecie(p, i, v) { const l = []; p.forEach((a, k) => { const b = p[(k + 1) % p.length]; if ((a[i] - v) * (b[i] - v) <= 0 && a[i] !== b[i]) l.push(a[1 - i] + (b[1 - i] - a[1 - i]) * (v - a[i]) / (b[i] - a[i])); }); return l.length > 1 ? [Math.min(...l), Math.max(...l)] : null; }
  /** Barierka po punktach [[x, z], ...]; nie da sie przez nia przejsc, ale widac przez nia i mozna wskazac podloge za nia. */
  barierka(y, pts, o = {}) {
    if (!o.bezBryly) rail(this.k, y, pts); for (let k = 0; k + 1 < pts.length; k++) { const [a, b] = [pts[k], pts[k + 1]], L = Math.hypot(b[0] - a[0], b[1] - a[1]); if (L > 1) this.mury.push({ x: (a[0] + b[0]) / 2, z: (a[1] + b[1]) / 2, hx: L / 2, hz: 0.8, c: (b[0] - a[0]) / L, s: (b[1] - a[1]) / L, y0: y - 2, y1: y + 20, b: 1 }); }
  }
  /** Prosta barierka wzdluz x na glebokosci `z`, z przerwami `luki` ([srodek, szerokosc]). */
  porecz(y, x0, x1, z, luki = []) {
    let a = x0; for (const [x, w] of luki.map(l => Array.isArray(l) ? l : [l, LUKA]).sort((p, q) => p[0] - q[0])) { if (x + w / 2 <= a || x - w / 2 >= x1) continue; if (x - w / 2 - a > 2) this.barierka(y, [[a, z], [x - w / 2, z]]); a = x + w / 2; } if (x1 - a > 2) this.barierka(y, [[a, z], [x1, z]]);
  }
  /**
   * Drabina na krawedz wyzszego pomostu, w plaszczyznie `z`. Kto sie wspina, stoi po stronie `kier` (+1 to z rosnace), twarza do niej, a na gorze robi krok przed siebie.
   * `gdy(S)` mowi, kiedy wolno na nia wejsc.
   */
  drabina({ x, z, y0, y1, kier, gdy, kosz = y1 - y0 > 70 }) {
    const { s } = this, p = 5, g = y1 + 21; s.with({ keep: true }, () => {
      for (const d of [-p, p]) { s.bar([x + d, y0, z], [x + d, g, z], 1.5, C.rail, 2.4); s.bar([x + d, g, z], [x + d, g, z - kier * 9], 1.5, C.rail); s.bar([x + d, g, z - kier * 9], [x + d, y1, z - kier * 9], 1.5, C.rail); s.box([x + d - 1.6, y0, z - 2.4], [x + d + 1.6, y0 + 1, z + 2.4], C.dark); }
      for (let y = y0 + 6; y < y1 - 2; y += 6) s.bar([x - p, y, z], [x + p, y, z], 1.1, C.steel); s.bar([x - p, y1 - 1, z], [x + p, y1 - 1, z], 1.8, C.steel);
      // Uchwyty do pomostu nad glowa, a przy dlugiej drabinie obrecze, zeby nie spasc plecami.
      if (kosz) { const n = 6, pkt = (y, k) => { const a = Math.PI * k / n; return [x - 8.5 * Math.cos(a), y, z + kier * 17 * Math.sin(a)]; }; for (let y = y0 + 48; y < g; y += 20) for (let k = 0; k < n; k++) s.bar(pkt(y, k), pkt(y, k + 1), 0.8, C.rail, 1.8); const gora = y0 + 48 + 20 * Math.floor((g - y0 - 48.01) / 20); for (const k of [1, 3, 5]) s.bar(pkt(y0 + 48, k), pkt(gora, k), 0.8, C.rail, 1.6); }
    });
    this.mury.push({ x, z, hx: p + 1, hz: 0.8, c: 1, s: 0, y0, y1: y1 - 3, b: 1, gdy }); this.drabiny.push({ x, z, kier, y0, y1, gdy });
  }
  slup(x, z, y0, y1, r = 5) { if (y1 - y0 < 2) return; this.s.box([x - r, y0, z - r], [x + r, y1, z + r], BELKA, { step: 60 }); this.s.box([x - 2 * r, y0, z - 2 * r], [x + 2 * r, y0 + 2.4, z + 2 * r], C.dark); this.mur(x - r, x + r, y0, y1, z - r, z + r); }
  /** Zastrzal od slupa do belki. */
  zastrzal(x, y, z, dx, dz, r = 60) { this.s.bar([x, y - r, z], [x + dx * r, y, z + dz * r], 5, BELKA); }
  /** Przejscie przez sciane: otwor, oscieznica i prog. `os`: wzdluz ktorej osi sie idzie. */
  przejscie(o) {
    const { s } = this, h = o.h ?? WYS, { x0, x1, z0, z1, y } = o, e = 3.5, f = o.f ?? OSCIEZNICA, wx = o.os !== 'z', a = wx ? [x0 - 1.5, x1 + 1.5] : [z0 - 1.5, z1 + 1.5], q = wx ? [z0, z1] : [x0, x1], B = (p0, p1, y0, y1) => wx ? s.box([a[0], y0, p0], [a[1], y1, p1], f) : s.box([p0, y0, a[0]], [p1, y1, a[1]], f);
    B(q[0] - e, q[0], y - 1, y + h + e); B(q[1], q[1] + e, y - 1, y + h + e); B(q[0], q[1], y + h, y + h + e); if (!o.bezProgu) { const p = wx ? { x0: a[0] - 3, x1: a[1] + 3, z0, z1 } : { x0, x1, z0: a[0] - 3, z1: a[1] + 3 }; s.box([p.x0 + 2, y - 2, p.z0], [p.x1 - 2, y, p.z1], KRATA); this.podlogi.push({ ...p, y }); }
    const d = { x0, x1, y0: y, y1: y + h, z0, z1 }; this.dziury.push(d); if (!o.gotowe) this.c.otwory.push({ ...d, ...(wx ? { x0: x0 - 1.2, x1: x1 + 1.2 } : { z0: z0 - 1.2, z1: z1 + 1.2 }), gdy: () => this.c.spacer }); for (const k of [0, 1]) { const [p0, p1] = k ? [q[1], q[1] + e] : [q[0] - e, q[0]]; wx ? this.mur(a[0], a[1], y, y + h, p0, p1) : this.mur(p0, p1, y, y + h, a[0], a[1]); }
  }
  /** Bieg schodow wzdluz x od (xa, ya) do (xb, yb), w pasie z0..z1. */
  schody(xa, xb, z0, z1, ya, yb, o = {}) {
    const { s } = this, n = Math.max(1, Math.round(Math.abs(yb - ya) / 4.2)), dx = (xb - xa) / n, dy = (yb - ya) / n, L = Math.hypot(xb - xa, yb - ya), wsk = v => ya + (yb - ya) * (v - xa) / (xb - xa);
    for (let k = 0; k < n; k++) { const [a, b] = od(xa + dx * k - Math.sign(dx) * 0.6, xa + dx * (k + 1)); s.box([a, ya + dy * (k + 1) - 1.6, z0 + 1.6], [b, ya + dy * (k + 1), z1 - 1.6], STOPIEN); }
    for (const z of [z0 + 0.8, z1 - 0.8]) { s.bar([xa, ya - 1, z], [xb, yb - 1, z], 1.6, BELKA, 8); if (o.gole) continue; const m = Math.max(1, Math.round(Math.abs(xb - xa) / 34)); for (let k = 0; k <= m; k++) { const x = xa + (xb - xa) * k / m; s.bar([x, wsk(x), z], [x, wsk(x) + 20, z], 1, C.rail); } for (const h of [20, 10]) s.bar([xa, ya + h, z], [xb, yb + h, z], h > 15 ? 1.1 : 0.8, C.rail); }
    const [x0, x1] = od(xa, xb); this.podlogi.push({ x0, x1, z0, z1, y: wsk(x0), dy: wsk(x1) - wsk(x0), os: 'x' });
    const m = 5; for (const z of [z0 + 0.8, z1 - 0.8]) for (let k = 0; k < m; k++) { const [a, b] = [x0 + (x1 - x0) * k / m, x0 + (x1 - x0) * (k + 1) / m], [p, q] = od(wsk(a), wsk(b)); this.mur(a, b, p - 5, q + 18, z - 0.8, z + 0.8, { b: 1 }); }
    // Pod niskim koncem biegu nie da sie stanac.
    const niski = ya < yb ? xa : xb, wys = Math.min(38 / Math.abs(yb - ya), 1), x = niski + (niski === xa ? xb - xa : xa - xb) * wys, y = Math.min(ya, yb); this.mur(x - 1, x + 1, y - 4, y + 32, z0, z1, { b: 1 }); return L;
  }
  /** Klatka schodowa na wielu poziomach: dwa tory obok siebie, spoczniki na obu koncach. `x` to koniec, przy ktorym wchodzi sie na poziomy, a `kier` strona, w ktora ida biegi. Przy `bok(y)` z dalszego spocznika na wysokosci `y` wychodzi sie dalej prosto. */
  klatka({ x, kier, z1, poziomy, plyty = true, dno = poziomy[0], bok = () => false }) {
    const z0 = z1 - 2 * TOR - ODSTEP, X = v => x + kier * v, tory = [[z0, z0 + TOR], [z1 - TOR, z1]], pol = (a, b) => { const [x0, x1] = od(X(a), X(b)); return { x0, x1, z0, z1 }; }, K = 2 * SPOCZNIK + BIEG;
    for (let j = 0; j + 1 < poziomy.length; j++) {
      const ya = poziomy[j], yb = poziomy[j + 1], n = 2 * Math.ceil((yb - ya) / (2 * 96)), dy = (yb - ya) / n;
      for (let k = 0; k < n; k++) { const tam = k % 2 === 0, a = tam ? SPOCZNIK : SPOCZNIK + BIEG, b = tam ? SPOCZNIK + BIEG : SPOCZNIK, y = ya + dy * (k + 1); this.schody(X(a), X(b), ...tory[tam ? 0 : 1], ya + dy * k, y);
        if (tam) { this.pomost([pol(SPOCZNIK + BIEG, K)], y); const s = [[X(SPOCZNIK + BIEG), z0 + 1], [X(K - 1), z0 + 1], [X(K - 1), z1 - 1], [X(SPOCZNIK + BIEG), z1 - 1]]; if (bok(y)) { this.barierka(y, s.slice(0, 2)); this.barierka(y, s.slice(2)); } else this.barierka(y, s); } else if (k + 1 < n) { this.pomost([pol(0, SPOCZNIK)], y); this.barierka(y, [[X(SPOCZNIK), z0 + 1], [X(1), z0 + 1], [X(1), z1 - 1], [X(SPOCZNIK), z1 - 1]]); } }
      if (plyty) { this.pomost([pol(0, SPOCZNIK)], yb); this.barierka(yb, [[X(1), z0], [X(1), z1 - 1], [X(SPOCZNIK), z1 - 1]]); }
    }
    // Na ostatnim poziomie nie ma juz biegu w gore, wiec nad dolnym biegiem stoi barierka.
    this.barierka(poziomy.at(-1), [[X(SPOCZNIK), z0], [X(SPOCZNIK), z0 + TOR + 1]]); const top = poziomy.at(-1); for (const v of [0, SPOCZNIK, SPOCZNIK + BIEG, K]) for (const z of [z0 - 3, z1 + 3]) if (!(z < z0 && v < SPOCZNIK + 1)) this.slup(X(v), z, dno, v < SPOCZNIK + 1 ? top : top - (poziomy.at(-1) - poziomy.at(-2)) / (2 * Math.ceil((poziomy.at(-1) - poziomy.at(-2)) / 192)), 3);
    return { z0, z1, x0: od(X(0), X(K))[0], x1: od(X(0), X(K))[1], w: od(X(0), X(SPOCZNIK)) };
  }
  tablica(tekst, x, y, z, o = {}) { this.tablice.push({ tekst, x, y, z, w: o.w ?? 60, h: o.h ?? 9, yaw: o.yaw ?? 0, styl: o.styl ?? 'nazwa' }); }
  miejsce(k, nazwa, grupa, x, y, z, o = {}) { this.miejsca.push({ k, nazwa, grupa, x, y, z, yaw: o.yaw ?? 0, pitch: o.pitch ?? 0, ukryte: !!o.ukryte }); }
  /** Sciany budynku jako przeszkody. */
  dom(h) {
    const { T } = this.c, y1 = h.top, hala = h.kind === 'hall'; this.sciana(h.x0, h.x1, -20, y1, h.D - T, h.D); this.sciana(h.x0, h.x1, -20, y1, -h.D, -h.D + T);
    if (h.shared !== 'x0' || hala) this.sciana(h.x0, h.x0 + T, -20, y1, -h.D, h.D); if (h.shared !== 'x1' || hala) this.sciana(h.x1 - T, h.x1, -20, y1, -h.D, h.D);
    const o = this.c.houses.find(q => q !== h); if (o && !hala && h.shared) { const x = h.shared === 'x1' ? h.x1 - T : h.x0; this.sciana(x, x + T, -20, y1, o.D - 1, h.D); this.sciana(x, x + T, o.top, y1, -h.D, h.D); }
    for (const x of h.xs ?? []) this.mur(x - 5, x + 5, 0, y1, h.D - T - 9, h.D - T); this.podlogi.push({ x0: h.x0, x1: h.x1, z0: -h.D, z1: h.D, y: 1.6 });
    this.strefy.push({ x0: h.x0, x1: h.x1, y0: -20, y1, z0: -h.D, z1: h.D, dom: h });
  }
  /** Brama w przedniej scianie: ta sama, ktora widac z zewnatrz, tylko otwarta. */
  brama(h) {
    const n = this.c.doors?.[this.c.houses.filter(q => !q.low).indexOf(h)]; if (!n) return null; const k = Math.min(1.7, this.c.H / 26), x = n[0], p = { x0: x - 30 * k + 4, x1: x + 30 * k - 4, z0: h.D - this.c.T - 1.5, z1: h.D + 2 }; this.przejscie({ ...p, y: 1.6, h: 58 * k, os: 'z', bezProgu: true, f: C.frame }); return { x, z: h.D };
  }
  /** Mury z wycietymi przejsciami, gotowe dla spaceru. */
  gotowe() { let l = this.sciany; for (const d of this.dziury) l = l.flatMap(b => wytnij(b, d)); for (const b of l) this.mur(b.x0, b.x1, b.y0, b.y1, b.z0, b.z1); this.sciany = []; return this; }
  /** Mur w ksztalcie walca o grubosci od `r0` do `r1`, zlozony z plyt; tam, gdzie jest przejscie, plyta ma w nim przerwe. */
  walec(cx, r0, r1, y0, y1, n = 72) {
    const a = 2 * Math.PI / n, hz = r1 * Math.tan(a / 2) + 0.5; for (let k = 0; k < n; k++) {
      const t = a * (k + 0.5), [co, si] = [Math.cos(t), Math.sin(t)], r = (r0 + r1) / 2, b = { x: cx + r * co, z: r * si, hx: (r1 - r0) / 2, hz, c: co, s: si }, X = Math.abs(co) * b.hx + Math.abs(si) * hz, Z = Math.abs(si) * b.hx + Math.abs(co) * hz;
      // Plyta ustepuje dopiero wtedy, gdy jej srodek wypada w przejsciu; reszte zaslaniaja boki oscieznicy.
      const d = this.dziury.filter(q => b.x + X > q.x0 && b.x - X < q.x1 && b.z + Z * 0.4 > q.z0 && b.z - Z * 0.4 < q.z1).sort((p, q) => p.y0 - q.y0); let y = y0; for (const q of d) { if (q.y0 > y) this.mury.push({ ...b, y0: y, y1: q.y0 }); y = Math.max(y, q.y1); } if (y < y1) this.mury.push({ ...b, y0: y, y1 });
    }
  }
  /**
   * Tablice z nazwa urzadzenia i liczbami z modelu. `poziomy` to barierki ({y, x0, x1, z}), a przy `stoi` podlogi, na ktorych tablica stoi na wlasnych nogach
   * tuz przed urzadzeniem; `przod(i)` mowi, jak daleko ono siega.
   */
  wskazniki(poziomy, przod) {
    const { M } = this.c, zajete = poziomy.map(() => []), pomin = new Set(['joint', 'containment', 'crane', 'yard', 'tower']), W = 44, H = 17.5;
    for (const i of M.items.filter(q => !pomin.has(q.kind) && q.name).sort((a, b) => (b.x1 - b.x0) * (b.y1 - b.y0) - (a.x1 - a.x0) * (a.y1 - a.y0))) {
      // Rdzen siedzi w zbiorniku, wiec jego tablica wisi nad tablica zbiornika: obok zaslanialyby sie nawzajem.
      const nad = i.kind === 'core' && this.pulpity.find(q => M.items.some(v => v.id === q.id && v.kind === 'vessel' && i.cx > v.x0 && i.cx < v.x1 && i.cy > v.y0 && i.cy < v.y1));
      if (nad) { const y = nad.y + nad.h + 2; this.s.box([nad.x - nad.w / 2 - 0.8, y - nad.h / 2 - 0.8, nad.z - 1.6], [nad.x + nad.w / 2 + 0.8, y + nad.h / 2 + 0.8, nad.z - 0.4], C.dark); this.pulpity.push({ id: i.id, nazwa: i.name, x: nad.x, y, z: nad.z, w: nad.w, h: nad.h }); continue; }
      let best = null; poziomy.forEach((p, n) => { if (i.cx < p.x0 + 4 || i.cx > p.x1 - 4) return; const v = Math.abs(i.cy - p.y - 34) + (i.y1 < p.y + 6 ? 90 : 0) + (i.y0 > p.y + 150 ? 60 : 0); if (!best || v < best.v) best = { v, n, p }; }); if (!best) continue;
      const { p } = best, l = zajete[best.n]; let x = clamp(i.cx, p.x0 + W / 2 + 2, p.x1 - W / 2 - 2), stop = 0; while (stop++ < 8) { const q = l.find(q => Math.abs(q - x) < W + 3); if (q === undefined) break; x = q + (x < q || x === q && i.cx < (p.x0 + p.x1) / 2 ? -1 : 1) * (W + 4); } if (stop > 8 || x < p.x0 + W / 2 || x > p.x1 - W / 2) continue; l.push(x);
      if (!p.stoi) {
        // Tablica wisi na samym urzadzeniu, na wysokosci wzroku i tym wieksza, im jest dalej; gdy urzadzenie tam nie siega, stoi na barierce.
        const f = przod(i), dal = p.z - f, wisi = dal > 14 && i.y1 > p.y + 40, r = wisi ? clamp(dal / 62, 1, 1.75) : 1, w = W * r, h = H * r; let y = wisi ? clamp(p.y + 40, i.y0 + h / 2 + 4, i.y1 - h / 2 - 4) : p.y + 29; if (wisi && ['pump', 'valve', 'relief', 'injection'].includes(i.kind)) y = Math.min(y, (i.kind === 'injection' ? (i.y0 + i.y1) / 2 : i.cy) - 6 - h / 2); let z = wisi ? f + 4 : p.z + 1.6;
        if (wisi) { x = i.cx; for (const q of this.pulpity) if (Math.abs(q.x - x) < (q.w + w) / 2 && Math.abs(q.y - y) < (q.h + h) / 2 && Math.abs(q.z - z) < 40) { y = q.y + (q.h + h) / 2 + 2; z = q.z; } for (const d of [-0.3, 0.3]) this.s.bar([x + d * w, y, z - 0.6], [x + d * w, y, Math.min(z - 4, f - 12)], 1.6, BELKA); this.s.box([x - w / 2 - 0.8, y - h / 2 - 0.8, z - 1.6], [x + w / 2 + 0.8, y + h / 2 + 0.8, z - 0.4], C.dark); }
        else for (const d of [-W / 2 + 4, W / 2 - 4]) this.s.box([x + d - 0.9, p.y, z - 2.2], [x + d + 0.9, p.y + 29 + H / 2, z - 0.4], BELKA);
        this.pulpity.push({ id: i.id, nazwa: i.name, x, y, z, w, h }); continue;
      }
      const z = przod(i) + 20; for (const d of [-W / 2 + 3, W / 2 - 3]) { this.s.box([x + d - 1, p.y, z - 2.6], [x + d + 1, p.y + 40, z - 0.8], BELKA); this.s.box([x + d - 3, p.y, z - 6], [x + d + 3, p.y + 1.2, z + 3], C.dark); } this.mur(x - W / 2, x + W / 2, p.y, p.y + 40, z - 3, z + 1, { b: 1 }); this.pulpity.push({ id: i.id, nazwa: i.name, x, y: p.y + 31, z, w: W, h: H });
    }
  }
}

/**
 * Urzadzenia, rury, fundamenty i ludzie z makiety tez zatrzymuja gracza. Mury powstaja z samej geometrii: na kazdym poziomie zaznaczam pola, w ktorych
 * na wysokosci ciala lezy jakis trojkat, i lacze je w prostokaty. Sciany budynkow i plaszcz obudowy maja juz wlasne mury, z przejsciami.
 */
export function przeszkody(c, b) {
  const { s } = c, E = 6, plaskie = b.podlogi.filter(p => !p.dy && !p.skala), poziomy = new Map(); for (const p of plaskie) { const k = Math.round(p.y), q = poziomy.get(k) ?? { y: p.y, x0: 1e9, x1: -1e9, z0: 1e9, z1: -1e9 }; q.x0 = Math.min(q.x0, p.x0); q.x1 = Math.max(q.x1, p.x1); q.z0 = Math.min(q.z0, p.z0); q.z1 = Math.max(q.z1, p.z1); poziomy.set(k, q); }
  const L = [...poziomy.values()].map(q => ({ ...q, n: Math.ceil((q.x1 - q.x0) / E), m: Math.ceil((q.z1 - q.z0) / E) })); for (const q of L) q.pola = new Uint8Array(q.n * q.m); const con = c.hala && c.M.find('containment'), domy = c.houses.filter(h => !h.low), wSrodku = (x, z) => domy.some(h => x > h.x0 + c.T + 4 && x < h.x1 - c.T - 4 && Math.abs(z) < h.D - c.T - 4);
  for (let t = 0; t < s.m; t++) {
    const i = s.tris[3 * t], g = s.skin[4 * i + 3], P = s.place, [a, d, e] = [3 * i, 3 * s.tris[3 * t + 1], 3 * s.tris[3 * t + 2]], hi = Math.max(P[a + 2], P[d + 2], P[e + 2]); if (g === G.walls && ![a, d, e].every(q => wSrodku(P[q], P[q + 2])) || g === G.containment && con && [a, d, e].some(q => Math.hypot(P[q] - con.cx, P[q + 2]) > con.hw - 22)) continue; const los = s.parts[s.part[i]]; if (los?.hidden) continue;
    const y0 = Math.min(P[a + 1], P[d + 1], P[e + 1]), y1 = Math.max(P[a + 1], P[d + 1], P[e + 1]), x0 = Math.min(P[a], P[d], P[e]), x1 = Math.max(P[a], P[d], P[e]), z0 = Math.min(P[a + 2], P[d + 2], P[e + 2]);
    for (const q of L) { if (y1 < q.y + 9 || y0 > q.y + 34 || x1 < q.x0 || x0 > q.x1 || z0 > q.z1 || hi < q.z0) continue; const A = clamp(Math.floor((x0 - q.x0) / E), 0, q.n - 1), B = clamp(Math.floor((x1 - q.x0) / E), 0, q.n - 1), C0 = clamp(Math.floor((z0 - q.z0) / E), 0, q.m - 1), D = clamp(Math.floor((hi - q.z0) / E), 0, q.m - 1); for (let j = C0; j <= D; j++) q.pola.fill(1, j * q.n + A, j * q.n + B + 1); }
  }
  b.pola = L; for (const q of L) {
    let byly = []; for (let j = 0; j <= q.m; j++) { const sa = []; if (j < q.m) for (let i = 0; i < q.n; i++) if (q.pola[j * q.n + i]) { const p = i; while (i < q.n && q.pola[j * q.n + i]) i++; sa.push([p, i]); }
      const dalej = []; for (const [p, r, od_] of byly) { const k = sa.findIndex(e => e[0] === p && e[1] === r); if (k >= 0) { dalej.push([p, r, od_]); sa.splice(k, 1); } else b.mur(q.x0 + p * E, q.x0 + r * E, q.y + 4, q.y + 30, q.z0 + od_ * E, q.z0 + j * E, { z_bryly: 1 }); } byly = [...dalej, ...sa.map(([p, r]) => [p, r, j])]; }
  }
}

