// Zniszczenia widziane od srodka. Kazda sala, w ktorej cos moze sie rozpasc, ma tu swoj obiekt: buduje sie przy pierwszej potrzebie,
// a po „Od nowa" sala jest znow cala. Dane bierze ze stanu symulacji (numery pol opisuje src/vr.rs).
import * as THREE from 'three';
import { Forma, farba, F } from './forma.js';
import { B } from './czesci.js';
import { luk, WAL } from './turbina.js';
import { material, stan } from './wyglad.js';
import { Wyrwa, tnij, szum3, szykuj } from './wyrwa.js';
import { Kleby, Plomienie, Iskry, Deszcz, Kurtyna, Stop, jasno, sadza } from './efekty.js';
import { tabliczka } from './czesci.js';
import { arkusz } from './napisy.js';
import { K } from '../styl.js';

const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), jest = v => Math.max(0, Math.min(1, v)), mix = (a, b, t) => a + (b - a) * t, gladko = (a, b, v) => { const t = jest((v - a) / (b - a)); return t * t * (3 - 2 * t); }, TAU = 2 * Math.PI;
export function losy(seed) { let a = seed >>> 0; return () => { a = a + 0x6d2b79f5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; }
/** Siatka z `Forma` w swietle sali, bez mapy: na rzeczy, ktorych nie bylo, gdy sala sie wypiekala. */
export function luzem(p, buduj, co = 'stale') { const f = new Forma(); if (p.styl) K.sale.nastaw(f); buduj(f); if (p.styl) K.sale.uprosc(f, p); const g = f.gotowe(f.uloz())[co].g, m = new THREE.Mesh(g, p.luzne ??= material('ruchome', p.u)); m.frustumCulled = false; return m; }

/** To samo z tabliczkami: grupa z bryla i napisami. */
export function zNapisami(p, buduj) {
  const f = new Forma(), g = new THREE.Group(); if (p.styl) K.sale.nastaw(f); buduj(f); if (p.styl) K.sale.uprosc(f, p); f.uloz(); const N = f.kosze.napisy; let ark = null; if (N) { ark = arkusz(f.napisy, { max: (co, v) => v || 1, zone: () => null, tablica: () => [] }); f.napisy.forEach((q, i) => { let [u0, v0, u1, v1] = ark.miejsca[i]; if (p.odbita) [u0, u1] = [u1, u0]; N.U.set([u0, v0, u1, v0, u1, v1, u0, v1], 8 * i); }); }
  for (const [k, q] of Object.entries(f.gotowe(f.wys))) { const m = new THREE.Mesh(q.g, k === 'napisy' ? material('napisy', p.u, { uniforms: { uNapisy: { value: ark.t } }, defines: { RUCHOME: 1 } }) : k === 'stale' ? p.luzne ??= material('ruchome', p.u) : material(k, p.u, { defines: { RUCHOME: 1 } })); m.frustumCulled = false; m.renderOrder = k === 'napisy' ? 2 : k === 'krata' ? 1 : 0; g.add(m); } return g;
}

/** Odlamki: kopie jednej bryly, ktore leca z `skad` po luku i zostaja tam, gdzie spadly. */
export class Odlamki {
  /** `l`: [{ do: [x, y, z], kat: Euler, skala, od: [x, y, z], czas, gora }] */
  constructor(p, geo, l) { this.l = l; this.mesh = new THREE.InstancedMesh(geo, p.luzne ??= material('ruchome', p.u), l.length); this.mesh.frustumCulled = false; this.m = new THREE.Matrix4(); this.q = new THREE.Quaternion(); this.e = new THREE.Quaternion(); this.a = V(); this.s = V(); for (const o of l) { o.q = new THREE.Quaternion().setFromEuler(o.kat); o.os = V(Math.random() - 0.5, Math.random() - 0.5, Math.random() - 0.5).normalize(); o.obr = 9 + 16 * Math.random(); } this.dlugo = Math.max(...l.map(o => o.czas)); p.root.add(this.mesh); }
  tick(t) {
    if (this.lezy && t >= this.dlugo) return; this.lezy = t >= this.dlugo; this.l.forEach((o, i) => { const k = jest(t / o.czas), w = 1 - k; this.a.set(mix(o.od[0], o.do[0], k), mix(o.od[1], o.do[1], k) + 4 * o.gora * k * w, mix(o.od[2], o.do[2], k)); this.q.setFromAxisAngle(o.os, w * o.obr).multiply(o.q); this.mesh.setMatrixAt(i, this.m.compose(this.a, this.q, this.s.setScalar(o.skala))); }); this.mesh.instanceMatrix.needsUpdate = true;
  }
  /** Nic nie laduje w graczu: to, co spadloby za blisko, spada o krok dalej. */
  omin(p) { for (const o of this.l) { const x = o.do[0] - p.x, z = o.do[2] - p.z, d = Math.hypot(x, z); if (d < 1.4 && Math.abs(o.do[1] - p.y) < 2.5) { const k = 1.7 / Math.max(d, 0.05); o.do = [p.x + (d > 0.05 ? x * k : 1.7), o.do[1], p.z + z * k]; } } }
  dispose() { this.mesh.removeFromParent(); this.mesh.geometry.dispose(); this.mesh.dispose(); }
}
/** Lopatka turbiny: skrecona, z choinka u nasady; `dl` to dlugosc w metrach, `zgiecie` ile koniec jest odgiety. */
export function lopatka(f, dl, sz, m, zgiecie = 0) {
  const R = []; for (let i = 0; i < 7; i++) { const t = i / 6, a = 0.3 + 0.9 * t, c = Math.cos(a), s = Math.sin(a), w = sz * (1 - 0.4 * t) / 2, g = 0.014 * (1 - 0.6 * t), z = zgiecie * t * t; R.push([[-w, 0], [-w * 0.4, g * 1.6], [w * 0.4, g * 1.4], [w, 0], [w * 0.4, -g * 0.2], [-w * 0.4, -g * 0.1]].map(([x, y]) => [x * c - y * s, dl * t - Math.abs(z) * 0.3, x * s + y * c + z])); } f.powloka(R, m, { r: 1, c: 1 }); for (const k of [0, 6]) f.kolo(R[k].reduce((a, q) => a.map((v, i) => v + q[i] / 6), [0, 0, 0]), [0, k ? 1 : -1, 0], sz * 0.12, m, { n: 6 }); f.box([-sz * 0.42, -0.12, -0.035], [sz * 0.42, 0, 0.035], m); f.box([-sz * 0.3, -0.18, -0.022], [sz * 0.3, -0.12, 0.022], m);
}
/** Wygieta blacha o poszarpanym brzegu: kawalek kadluba o promieniu `R`. */
export function blacha(f, lx, la, R, m, seed, wgniot = 0.18) {
  const X = 9, A = 9, r = losy(seed), k = r() * 50, war = (s, na) => { const l = []; for (let i = 0; i <= X; i++) { const u = i / X * 2 - 1, w = []; for (let j = 0; j <= A; j++) { const v = j / A * 2 - 1, br = 1 - 0.16 * szum3(u * 3 + k, v * 3, 7) * Math.max(Math.abs(u), Math.abs(v)) ** 6 * 2, a = v * la / R / 2 * br, g = wgniot * (szum3(u * 1.4 + k, v * 1.4, 3) - 0.5) * 2, q = R + g + s; w.push([u * lx / 2 * br, q * Math.cos(a) - R, q * Math.sin(a)]); } l.push(w); } f.powloka(l, na > 0 ? m : { ...m, c: m.c.map(c => c * 0.35), brud: 0.8 }, { zamkniety: false, na, r: 1, c: 1 }); }; war(0, 1); war(-0.018, -1);
}

/** Rozerwana czesc niskoprezna: wirnik wybil kadlub, lopatki leza po hali, plonie olej, a przy generatorze wodor. */
class Turbina {
  constructor(sp, p) { this.sp = sp; this.p = p; }
  _miejsca() { const N = this.p.o.N ?? 3; return { x: 28.5 + 10.5 / 2 - 0.3, L: 8.4, xG: 28.5 + N * 10.5 + 0.4 }; }
  /** Dziura: rozdarcie w plaszczyznie wirnika i wyrwa od strony galerii. */
  _ksztalt() {
    const { x } = this._miejsca(), cx = x + 0.7, cy = 3.7, cz = 2.3; return { f: p => { const n = (szum3(p.x * 1.3, p.y * 1.3, p.z * 1.3) - 0.5) * 0.9 + (szum3(p.x * 4, p.y * 4, p.z * 4) - 0.5) * 0.28, e = (Math.hypot((p.x - cx) / 2.0, (p.y - cy) / 1.35, (p.z - cz) / 1.7) - 1) * 1.45, s = Math.max(Math.abs(p.x - cx + 0.25 * Math.sin(p.z)) - 0.16, 1.9 - p.y, -2.6 - p.z); return Math.min(e, s) + n * (e < s + 0.3 ? 0.75 : 0.35); },
      gnij: (p, f, n) => { const k = Math.exp(-f / 0.34), g = 0.35 + 1.1 * szum3(p.x * 1.7 + 9, p.y * 1.7, p.z * 1.7); return p.addScaledVector(n, 0.72 * k * g).add(V((p.x - cx) * 0.16, (p.y - cy) * 0.10, (p.z - cz) * 0.12).multiplyScalar(k * g)); }, lo: [x - 4.6, 0.9, -4.9], hi: [x + 4.6, 6.4, 5.2], drobno: 0.13, pas: 1.3, grubo: 2.2, kopec: [0.30, 1.6] };
  }
  *_praca() { const w = this.wyrwa = new Wyrwa(this.p, this._ksztalt(), false); while (!w.krok(0)) yield; yield* this._buduj(); }
  *_buduj() {
    const { p } = this, { x, L, xG } = this._miejsca(), r = losy(7), g = this.g = new THREE.Group(), stal = { ...B.stal, brud: 0.25 }, ciemny = farba(0x4a4540, { tex: F.odlew, rough: 0.6, metal: 0.5, brud: 0.8 }), kad = farba(0, { tex: F.odlew, rough: 0.42, brud: 0.5 }); kad.c = [...(this.wyrwa.barwa ?? [200, 195, 170])]; g.visible = false; p.root.add(g);
    // Wnetrze kadluba, kierownice i wirnik, ktory wyskoczyl z lozysk.
    const srodek = luzem(p, f => { const W = 4.2, H = 3.65, R = 0.95, l = []; for (const u of [0.02, 0.2, 0.5, R, ...[0.3, 0.45, 0.6, 0.75].map(t => t * L), L - R, L - 0.5, L - 0.2, L - 0.02]) { const d = Math.min(R, u, L - u), k = R - Math.sqrt(Math.max(0, R * R - (R - d) ** 2)); l.push(luk(W - k, H - k, 0.82, 28).map(([z, y]) => [x - L / 2 + u, WAL + 0.1 + y, z])); } f.powloka(l, ciemny, { zamkniety: false, na: -1, r: 1, c: 1 }); }), o = this._ksztalt(), G = srodek.geometry, t = Array.from({ length: G.index.count / 3 }, (_, i) => i); yield; srodek.geometry = (yield* tnij(G, t, { ...o, spod: null, gnij: null, kopec: [0.6, 2.4, 1] })) ?? G; if (srodek.geometry !== G) G.dispose(); g.add(srodek);
    g.add(luzem(p, f => { f.plyta([x - L / 2, 0.4, -4.1], [L, 0, 0], [0, 0, 8.2], [0, 1, 0], ciemny); for (const s of [-1, 1]) { f.plyta([x + s * (L / 2 - 0.05), 0.4, -3.4], [0, 0, 6.8], [0, 3, 0], [-s, 0, 0], ciemny); for (const [d, a] of [[1.1, 2.75], [2.1, 2.5], [2.9, 2.2]]) for (const q of [-1, 1]) f.kolo([x + s * d + q * 0.05, WAL + 0.1, 0], [q, 0, 0], a, stal, { n: 40, r0: a * 0.62 }); } for (const z of [-4.12, 4.12]) f.plyta([x - L / 2, 0.4, z], [L, 0, 0], [0, 0.9, 0], [0, 0, -Math.sign(z)], ciemny); }));
    yield; const wir = this.wirnik = luzem(p, f => { f.obrot([[0, -L / 2 - 0.3], [0.3, -L / 2 - 0.3], [0.3, -2.9], [0.45, -2.8], [0.62, -0.8], [0.62, 0.8], [0.45, 2.8], [0.3, 2.9], [0.3, L / 2 + 0.1], [0, L / 2 + 0.1]], stal, { os: 'x', n: 28 }); for (const s of [-1, 1]) [[3.0, 1.95], [2.35, 1.62], [1.75, 1.36], [1.2, 1.15]].forEach(([d, T], j) => { const q = T * 0.52; f.obrot([[0.4, s * d - 0.1], [q, s * d - 0.08], [q, s * d + 0.08], [0.4, s * d + 0.1]], stal, { os: 'x', n: 28 }); const n = 46 - 4 * j; for (let i = 0; i < n; i++) { const a = TAU * i / n, zla = szum3(i * 0.35, j * 3 + s, 2); if (zla > 0.60) continue; const dl = (T - q) * (zla > 0.5 ? 0.35 + 0.4 * r() : 1); f.at([s * d, q * Math.cos(a), q * Math.sin(a)], () => lopatka(f, dl, 0.26 - 0.03 * j, stal, (r() - 0.5) * (zla > 0.38 ? 0.7 : 0.12)), { pitch: a }); } }); }); wir.position.set(x + 0.15, WAL + 1.0, 0.45); wir.rotation.set(0.7, 0.05, 0.13); g.add(wir);
    // Plama oleju pod kadlubem i osmalona posadzka.
    yield; const plama = (cx, cz, a, b, m, y, k) => { const l = Array.from({ length: 90 }, (_, i) => { const q = TAU * i / 90, d = 0.62 + 0.5 * szum3(Math.cos(q) * 1.6 + k, Math.sin(q) * 1.6, k) + 0.12 * szum3(Math.cos(q) * 6, Math.sin(q) * 6 + k, k); return [cx + a * d * Math.cos(q), cz + b * d * Math.sin(q)]; }); return luzem(p, f => f.at([0, y, 0], () => f.slup(l.map(([u, v]) => [u, -v]), 0, 0.002, m, { bez: '-z' }), { pitch: -Math.PI / 2 })); }; g.add(sadza([x + 0.4, 0.004, 7.3], [0, 1, 0], 5.4, 3.2), sadza([x + 0.9, 1.6, 4.5], [0, 0, 1], 3.4, 1.5, 0.7, [0, 1, 0]), sadza([xG + 1.4, 0.004, 3.4], [0, 1, 0], 3.2, 2.2), plama(x + 0.2, 6.9, 2.7, 1.5, farba(0x0b0907, { tex: F.gladki, rough: 0.04, brud: 0 }), 0.007, 5), plama(xG + 1.0, 3.3, 1.7, 0.9, farba(0x0b0907, { tex: F.gladki, rough: 0.04, brud: 0 }), 0.007, 9));
    // Odlamki. Kazdy leci z dziury i spada na wolna posadzke.
    yield; const od = () => [x + 0.7 + (r() - 0.5) * 2, 3.6 + r(), 2 + r()], wolne = (R0, R1, przod) => { for (let k = 0; k < 60; k++) { const a = przod ? 0.15 + r() * (Math.PI - 0.3) : r() * TAU, d = mix(R0, R1, r()), X = x + Math.cos(a) * d * 1.5, Z = 3 + Math.sin(a) * d; if (Z > 14.8 || Z < -15) continue; if (p.mury.some(m => { if (m.y0 > 1.5 || m.y1 < 0.1) return false; const u = (p.odbita ? -X : X) - m.x, v = Z - m.z; return m.r ? Math.hypot(u, v) < m.r + 0.5 : Math.abs(u * m.c + v * m.s) < m.hx + 0.5 && Math.abs(v * m.c - u * m.s) < m.hz + 0.5; })) continue; if (Math.abs(this.sp.podloga(p.odbita ? -X : X, Z, 0.1, p) ?? 9) > 0.02) continue; return [X, Z]; } return null; };
    const rzuc = (n, R0, R1, daj) => Array.from({ length: n }, () => { const q = wolne(R0, R1, r() < 0.8); if (!q) return null; return { od: od(), czas: 0.9 + 1.1 * r(), gora: 1.5 + 5 * r(), skala: 1, ...daj(q, r) }; }).filter(Boolean), geo = b => luzem(p, b).geometry;
    this.lataja = []; for (const zrob of [
      () => new Odlamki(p, geo(f => lopatka(f, 0.95, 0.24, stal, 0.16)), rzuc(26, 3.2, 12, ([X, Z]) => ({ do: [X, 0.05, Z], kat: new THREE.Euler(Math.PI / 2 + (r() - 0.5) * 0.1, 0, r() * TAU), skala: 0.7 + 0.4 * r() }))),
      () => new Odlamki(p, geo(f => blacha(f, 1.5, 1.2, 2.6, kad, 11)), rzuc(5, 3.6, 8, ([X, Z]) => ({ do: [X, 0.12, Z], kat: new THREE.Euler(r() < 0.5 ? 0 : Math.PI, r() * TAU, 0.06), skala: 0.7 + 0.5 * r() }))),
      () => new Odlamki(p, geo(f => blacha(f, 0.6, 0.45, 1.5, kad, 23, 0.12)), rzuc(18, 2.8, 11, ([X, Z]) => ({ do: [X, 0.05, Z], kat: new THREE.Euler(r() < 0.5 ? 0 : Math.PI, r() * TAU, 0.05), skala: 0.5 + 0.8 * r() }))),
      () => new Odlamki(p, geo(f => { f.walec([0, -0.06, 0], [0, 0.06, 0], 0.034, B.sruba, { n: 6 }); }), rzuc(34, 2.5, 13, ([X, Z]) => ({ do: [X, 0.032, Z], kat: new THREE.Euler(Math.PI / 2, 0, r() * TAU), skala: 0.7 + 0.6 * r() }))),
      () => new Odlamki(p, geo(f => f.box([-0.05, -0.03, -0.04], [0.05, 0.03, 0.04], kad, { faza: 0.01 })), rzuc(46, 2.4, 10, ([X, Z]) => ({ do: [X, 0.02, Z], kat: new THREE.Euler(r(), r() * 6, r()), skala: 0.4 + 1.1 * r() }))),
      // Kilka lopatek wbilo sie w sciane i w dach.
      () => new Odlamki(p, geo(f => lopatka(f, 0.95, 0.24, stal, 0.1)), [[x + 3, 4.4, 17.9, 0.3], [x - 4, 4.9, 17.92, -0.5], [x + 6.5, 13.6, 17.9, 0.8], [x - 1, 19.75, 6, 0], [x + 2.4, 19.7, -4, 0.4]].map(([X, Y, Z, a]) => ({ od: od(), do: [X, Y, Z], czas: 0.5 + 0.3 * r(), gora: 0.4, skala: 0.9, kat: Z > 17 ? new THREE.Euler(-Math.PI / 2 + a * 0.4, a, 0) : new THREE.Euler(Math.PI + a, 0, a) }))),
    ]) { yield; const o = zrob(); this.lataja.push(o); g.add(o.mesh); }
    // Ogien, dym, para i iskry.
    yield; const ogA = [[-1.9, 0, 7.1, 0.7, 1.2], [-1.3, 0, 6.5, 0.9, 1.9], [-0.7, 0, 7.2, 0.9, 1.6], [-0.3, 0, 6.5, 1.2, 2.8], [0.5, 0, 7.0, 1.2, 2.5], [0.9, 0, 6.4, 1.1, 3.1], [1.6, 0, 6.9, 1.0, 2.0], [0.2, 0, 7.7, 0.9, 1.3], [2.2, 0, 7.2, 0.7, 1.1], [2.0, 0, 6.4, 0.8, 1.7], [0.2, 2.4, 2.2, 1.0, 2.2], [0.8, 2.6, 2.9, 0.8, 1.5], [1.4, 2.3, 2.3, 1.0, 2.5]].map(([a, b, c, d, e]) => [x + a, b, c, d, e]), ogB = [[0.2, 1.7, 0.9, 1.0, 2.6], [0.1, 2.1, -0.6, 1.0, 2.9], [0.7, 3.6, 0.5, 1.3, 3.6], [1.6, 3.7, -0.5, 1.2, 3.1], [2.3, 3.7, 0.4, 1.2, 2.8], [3.2, 3.6, 0.1, 0.9, 2.1], [0.1, 0, 3.1, 0.9, 1.6], [0.8, 0, 3.4, 1.0, 2.2], [1.6, 0, 3.0, 1.0, 1.9], [2.2, 0, 3.5, 0.7, 1.2]].map(([a, b, c, d, e]) => [xG + a, b, c, d, e]);
    this.ogien = [new Plomienie(ogA), new Plomienie(ogB)]; this.ognisko = [[x + 0.4, 1.8, 6.4], [xG + 1.2, 4.4, 1.2]]; this.dym = [new Kleby(26, { skad: [x + 0.3, 2.2, 6.2], szer: 1.6, v: [0, 2.2, 0], rozrzut: 0.5, r: [0.7, 3.4], zyje: 9, sufit: 16.8, barwa: [0.17, 0.155, 0.14], zar: [0.5, 0.17, 0.03], alfa: 0.6 }), new Kleby(30, { skad: [xG + 1.2, 5.2, 0], szer: 1.3, v: [0, 2.6, 0], rozrzut: 0.6, r: [0.8, 3.8], zyje: 9, sufit: 16.8, barwa: [0.17, 0.155, 0.14], zar: [0.6, 0.2, 0.04], alfa: 0.62 })];
    this.para = new Kleby(60, { skad: [x + 0.7, 3.6, 2.2], szer: 0.9, v: [0, 6.5, 2.4], rozrzut: 1.6, r: [0.35, 2.6], zyje: 3.4, opor: 0.8, unosi: 0.6, sufit: 17.5, barwa: [0.92, 0.94, 0.96], alfa: 0.5 }); this.pyl = new Kleby(34, { skad: [x + 0.4, 1.2, 5.5], szer: 3.2, v: [0, 0.8, 1.2], rozrzut: 2.4, r: [0.5, 2.8], zyje: 6, opor: 0.9, barwa: [0.62, 0.58, 0.52], alfa: 0.42, raz: -100, start: 0.5 }); this.iskry = new Iskry(220, { skad: [x + 0.7, 3.8, 2.4], v: [0, 6, 3], rozrzut: 8, zyje: 2.2, raz: -100, start: 1.2 });
    for (const o of [...this.ogien, ...this.dym, this.para, this.pyl, this.iskry]) g.add(o.mesh);
  }
  /** `S[80]`: co zniszczylo turbine (1 woda, 2 lopatka, 3 obroty), `S[81]`: ile sekund temu, `S[87]`: ile wodoru zostalo. */
  tick(dt, S, tu) {
    const jak = S[80], t = S[81], { p } = this, Y = p.u.uDym.value; this.drzy = tu ? S[82] : 0;
    if (!(jak > 1)) { if (this.g?.visible) { this.g.visible = false; this.wyrwa.cofnij(); } Y.y = Math.max(0, Y.y - dt * 0.01); if (jak < 1 && (S[82] > 0.15 || S[5] > 1.08)) szykuj(this, this.sp.vr ? 3 : 6); this.swieci = 0; return; }
    if (!this.g?.visible) { szykuj(this, 1e9); if (tu) for (const o of this.lataja) o.omin(this.p.tam(this.sp.p)); this.g.visible = true; this.wyrwa.pokaz(); const c = stan.uCzas.value - t; this.pyl.ustaw({ raz: c }); this.iskry.ustaw({ raz: c }); for (const o of this.lataja) o.lezy = false; }
    for (const o of this.lataja) o.tick(t); const j = jasno(p), pali = Math.sqrt(S[87]) * gladko(1.4, 5, t); this.ogien[0].tick(pali); this.ogien[1].tick(pali * gladko(2, 8, t)); this.para.tick(Math.exp(-t / 7), j); this.pyl.tick(t < 9 ? 1 : 0, j); this.iskry.tick(t < 5 ? 1 : 0); for (const d of this.dym) d.tick(pali * gladko(2, 7, t), Math.max(j, 0.12));
    // Dym zbiera sie pod dachem i opuszcza coraz nizej, a gdy ogien zgasnie, powoli uchodzi klapami.
    const cel = pali > 0.05 ? 0.10 * Math.min(1, pali * 1.4) : 0; Y.y += (cel - Y.y) * (1 - Math.exp(-dt / (cel > Y.y ? 12 : 60))); Y.x += ((pali > 0.05 ? 10.4 : 15) - Y.x) * (1 - Math.exp(-dt / 25)); if (t > 60 && !this.byl) { Y.x = 10.4; Y.y = cel; } this.byl = true;
    const o = this.p.tam(this.sp.p), [a, b] = this.ognisko.map(q => Math.hypot(q[0] - o.x, q[1] - o.y, q[2] - o.z)); this.swieci = pali; this.gdzie = this.ognisko[a < b + 6 ? 0 : 1];
  }
  dispose() { this.wyrwa?.dispose(); }
}

/** Wyposazenie obudowy PWR od srodka: deszcz z dysz pod kopula, plytki rekombinatorow, misa na stopiony rdzen pod reaktorem i wymiennik zbiornika z dachu. */
class Kopula {
  constructor(sp, p) { this.sp = sp; this.p = p; }
  get kit() { const i = this.sp.app.plant.layout.items.find(q => q.kind === 'containment'); return i?.kit ? { ...i.kit, at: i.at } : null; }
  _buduj(k) {
    this.g?.removeFromParent(); this.wyrwa?.dispose(); this.wyrwa = null; const { p } = this, g = this.g = new THREE.Group(), wiele = (p.o.petle ?? 3) > 3, R = wiele ? 22 : 19, YS = 25, YK = R * 0.66, YD = -11, sc = (r, a, y) => [r * Math.cos(a), y, r * Math.sin(a)]; p.root.add(g); const tyl = (f, a, y, b, w = 0) => f.at(sc(R - w, a, y), b, { yaw: Math.atan2(-Math.cos(a), -Math.sin(a)) });
    if (k.spray) { this.deszcz = new Deszcz([[0, YS + YK * 0.50 - 0.34, 0, R * 0.80, 64], [0, YS + YK * 0.76 - 0.34, 0, R * 0.52, 48]], { n: 3200, stozek: 4.5 }); this.kurtyny = [new Kurtyna(R * 0.80, YS + YK * 0.50 - 0.34), new Kurtyna(R * 0.52, YS + YK * 0.76 - 0.34)]; g.add(...this.kurtyny.map(k => k.mesh)); this.mgla = new Kleby(26, { skad: [0, 0.1, 0], szer: R * 0.8, v: [0, 0.35, 0], rozrzut: 0.4, r: [0.8, 2.6], zyje: 5, barwa: [0.8, 0.86, 0.9], alfa: 0.16 }); g.add(this.deszcz.mesh, this.mgla.mesh); }
    if (k.plates) {
      const zar = this.zar = Array.from({ length: 7 }, () => V()), blach = farba(0xc4c9cb, { tex: F.gladki, rough: 0.4, metal: 0.5, brud: 0.1 }), ciem = farba(0x3c4144, { tex: F.gladki, rough: 0.6, brud: 0.3 }), katy = [[Math.PI / 2 + 0.42, 1.1], [Math.PI / 2 - 0.62, 1.1], [-Math.PI / 2 + 0.5, 1.1], [-Math.PI / 2 - 0.62, 1.1], [0.2, 12.4], [1.5, 12.4], [2.7, 12.4], [3.9, 12.4], [5.2, 12.4]];
      g.add(zNapisami(p, f => { for (const [a, y] of katy) tyl(f, a, y, () => { f.box([-0.72, 0.42, 0.12], [0.72, 1.5, 0.62], blach, { faza: 0.012, bez: '-y' }); f.box([-0.78, 1.5, 0.08], [0.78, 1.56, 0.70], blach, { faza: 0.01 }); for (let i = 0; i < 4; i++) f.box([-0.64, 1.18 + i * 0.075, 0.62], [0.64, 1.21 + i * 0.075, 0.635], ciem, { bez: '-z' }); for (const x of [-0.72, 0.70]) f.box([x, 0, 0.12], [x + 0.02, 0.42, 0.62], blach); f.box([-0.72, 0, 0.12], [0.72, 0.42, 0.14], ciem); for (const x of [-0.6, 0.6]) f.box([x - 0.05, 0.1, 0], [x + 0.05, 1.4, 0.12], ciem); if (y < 3) { tabliczka(f, 'REKOMBINATOR WODORU', [0, 1.02, 0.625], [0, 0, 1], 1.16, 0.17, 'zolta'); } }); }));
      const pl = luzem(p, f => { const m = farba(0xffffff, { tex: F.gladki, rough: 0.55, brud: 0.2, glow: 0.16, grupa: 4 }); m.c = [120, 124, 126]; for (const [a, y] of katy) tyl(f, a, y, () => { for (let i = 0; i < 27; i++) f.box([-0.66 + i * 0.0505, 0.05, 0.17], [-0.655 + i * 0.0505, 0.40, 0.58], m, { d: 0.3 }); }); }); pl.material = material('ruchome', p.u, { uniforms: { uMoc: { value: zar } } }); g.add(pl); this.wodna = katy.slice(0, 4).map(([a, y]) => { const [x, , z] = sc(R - 0.45, a, 0), o = new Kleby(8, { skad: [x, y + 1.6, z], szer: 0.4, v: [0, 0.8, 0], rozrzut: 0.15, r: [0.15, 0.7], zyje: 3, barwa: [0.9, 0.92, 0.95], alfa: 0.28 }); g.add(o.mesh); return o; });
    }
    if (k.dish) { // Okno w betonowej oslonie na poziomie pomp: za nim niska komora wylozona cegla, na ktorej stop ma sie rozlac i zakrzepnac.
      const X = 4.6, y0 = YD + 0.45, y1 = YD + 2.25, xl = -4.1, xp = 0.3; this.wyrwa = new Wyrwa(p, { f: q => Math.max(xl - q.x, q.x - xp, y0 - q.y, q.y - y1, Math.abs(q.z - X) - 0.4) - 0.07, lo: [xl - 0.4, YD, X - 0.2], hi: [xp + 0.4, y1 + 0.4, X + 0.2], drobno: 0.12, pas: 0.05, spod: null }); this.wyrwa.pokaz();
      const cegla = farba(0x9a5f43, { tex: F.plytki, rough: 0.8, brud: 0.5 }), jasna = farba(0xb9a184, { tex: F.plytki, rough: 0.85, brud: 0.4 }), bet = farba(0x77766f, { tex: F.beton, rough: 0.9, brud: 0.5 }), st = farba(0xd0a636, { tex: F.gladki, rough: 0.45, brud: 0.2 });
      g.add(zNapisami(p, f => { const a = X - 0.02, b = -4.2, x0 = -4.4, x1 = 4.4, Y = YD + 0.03, T = YD + 3.1, L = x1 - x0, G = a - b, sciana = (o, u, n) => { f.plyta(o, u, [0, 0.9, 0], n, cegla); f.plyta([o[0], Y + 0.9, o[2]], u, [0, T - Y - 0.9, 0], n, bet); }; f.plyta([x0, Y, b], [L, 0, 0], [0, 0, G], [0, 1, 0], jasna); f.plyta([x0, T, b], [L, 0, 0], [0, 0, G], [0, -1, 0], bet); sciana([x0, Y, b], [0, 0, G], [1, 0, 0]); sciana([x1, Y, b], [0, 0, G], [-1, 0, 0]); sciana([x0, Y, b], [L, 0, 0], [0, 0, 1]); sciana([xp, Y, a], [x1 - xp, 0, 0], [0, 0, -1]); sciana([x0, Y, a], [xl - x0, 0, 0], [0, 0, -1]); f.plyta([xl, Y, a], [xp - xl, 0, 0], [0, y0 - Y, 0], [0, 0, -1], cegla); f.plyta([xl, y1, a], [xp - xl, 0, 0], [0, T - y1, 0], [0, 0, -1], bet);
        f.obrot([[1.35, T - 0.5], [1.35, T], [1.6, T], [1.6, T - 0.55], [1.35, T - 0.5]], B.stal, { n: 36, na: -1 }); f.kolo([0, T - 0.02, 0], [0, -1, 0], 1.34, farba(0x0c0b0a, { rough: 0.9 }), { n: 32 }); for (let i = 0; i < 4; i++) f.walec([x0, Y + 1.25 + i * 0.22, b + 0.08], [x1, Y + 1.25 + i * 0.22, b + 0.08], 0.045, B.miedz, { n: 10 });
        for (const x of [xl - 0.14, xp]) f.box([x, y0 - 0.12, X - 0.25], [x + 0.14, y1 + 0.12, X + 0.08], st, { faza: 0.01 }); for (const y of [y0 - 0.12, y1]) f.box([xl, y, X - 0.25], [xp, y + 0.12, X + 0.08], st, { faza: 0.01 }); for (let i = 1; i < 12; i++) f.walec([xl + i * (xp - xl) / 12, y0, X - 0.06], [xl + i * (xp - xl) / 12, y1, X - 0.06], 0.022, st, { n: 8 }); tabliczka(f, 'MISA NA STOPIONY RDZEŃ', [(xl + xp) / 2, y1 + 0.42, X + 0.09], [0, 0, 1], 3.6, 0.36, 'niebieska'); }));
      this.stop = new Stop(4.0); this.stop.mesh.position.set(-0.3, YD + 0.09, 0.2); this.opar = new Kleby(16, { skad: [-1.5, YD + 0.3, 1.5], szer: 2.2, v: [0, 0.9, 0.4], rozrzut: 0.3, r: [0.4, 1.8], zyje: 4, sufit: YD + 2.9, barwa: [0.75, 0.7, 0.66], zar: [0.3, 0.1, 0.02], alfa: 0.3, ...K?.efekty.opar }); g.add(this.stop.mesh, this.opar.mesh); this.YD = YD;
    }
    if (k.roof) g.add(luzem(p, f => { // Wymiennik pod kopula: woda ze zbiornika na dachu krazy w nim sama i odbiera cieplo parze.
      const y = YS - 2.6, m = B.miedz, r = R - 0.62; for (const h of [0, 2.2]) f.obrot(Array.from({ length: 9 }, (_, i) => [r + 0.12 * Math.cos(TAU * i / 8), y + h + 0.12 * Math.sin(TAU * i / 8)]), B.niebieski, { n: 72, ostro: 60 }); for (let i = 0; i < 108; i++) { const a = TAU * i / 108; f.walec(sc(r, a, y), sc(r, a, y + 2.2), 0.045, m, { n: 7, kon: [] }); } for (const a of [0.5, 0.62]) f.rura([sc(r, a, y + (a > 0.6 ? 2.2 : 0)), sc(r + 0.35, a, y + 2.4), sc(r + 0.3, a, YS + 1.5), sc(R + 0.5, a, YS + 3)], 0.16, B.niebieski, { luk: 0.4, n: 14 }); }));
  }
  tick(dt, S, tu) {
    const k = this.kit, id = JSON.stringify(k); if (id !== this.id) { this.id = id; if (k && (k.spray || k.plates || k.dish || k.roof)) this._buduj(k); else if (this.g) { this.g.visible = false; this.wyrwa?.cofnij(); } } this.swieci = 0; if (!k || !this.g) return; const { p } = this, j = jasno(p), dol = this.sp.p.y < -2;
    if (k.spray) { this.leje = (this.leje ?? 0) + ((S[77] > 0.5 ? 1 : 0) - (this.leje ?? 0)) * (1 - Math.exp(-dt / 1.2)); if (this.leje < 0.003) this.leje = 0; this.deszcz.tick(dol ? 0 : this.leje, Math.max(0.12, j)); for (const o of this.kurtyny) o.tick(dol ? 0 : this.leje, Math.max(0.1, j)); this.mgla.tick(dol ? 0 : this.leje, j); const M = p.u.uMokro; M.value = this.leje > 0.5 ? Math.min(1, M.value + dt / 6) : Math.max(0, M.value - dt / 60); this.deszczu = this.leje * (dol ? 0.35 : 1); }
    if (k.plates) { const h = S[k.at + 5] || 0, w = jest(h); this.zar[4].set(0.02 + 3.2 * w ** 1.4, 0.02 + 0.45 * w ** 2.2, 0.02 + 0.08 * w ** 4); for (const o of this.wodna) o.tick(gladko(0.1, 0.5, w), j); }
    if (k.dish) { const v = S[78]; this.stop.tick(v, jest((S[42] - 400) / 2000)); this.opar.tick(dol ? Math.min(1, v * 3) : 0, Math.max(j, 0.3)); if (dol && v > 0.02) { this.swieci = 0.9 * Math.min(1, v * 3); this.gdzie = [-1.8, this.YD + 1.3, 3.4]; this.zasieg = 13; } }
  }
  dispose() { this.wyrwa?.dispose(); }
}

const SALE = [[/^maszynownia/, Turbina], [/^kopula/, Kopula]];
/** Dopisuje sale: `re` pasuje do nazwy mapy swiatla. Hale reaktorow sa w `wybuch.js`. */
export function sala(re, K) { SALE.push([re, K]); }
export class Zniszczenia {
  constructor(sp) { this.sp = sp; this.sale = new Map(); }
  /** Wolane co klatke, takze dla sal, w ktorych gracza akurat nie ma, zeby wszedl do gotowych. */
  tick(dt, S, p) {
    this.swieci = 0; this.gdzie = null; this.barwa = null; this.drzy = 0; this.deszczu = 0; for (const s of this.sp.sale.values()) { const K = SALE.find(([r]) => r.test(s.mapa))?.[1]; if (!K || !s.ready || !s.siatki) continue; let z = this.sale.get(s); if (!z) this.sale.set(s, z = new K(this.sp, s)); if (s !== p && !s.root.visible) continue; z.tick(dt, S, s === p); if (s === p) { this.barwa = z.barwa; this.swieci = z.swieci ?? 0; this.gdzie = z.gdzie; this.zasieg = z.zasieg; this.drzy = z.drzy ?? 0; this.deszczu = z.deszczu ?? 0; } }
    for (const s of this.sale.keys()) if (![...this.sp.sale.values()].includes(s)) this.sale.delete(s);
  }
  dispose() { this.sale.clear(); }
}
