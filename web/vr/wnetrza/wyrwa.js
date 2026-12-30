// Dziura w gotowej sali: trojkaty wokol niej dziela sie na drobne, to, co w srodku, znika, a brzegi odginaja sie jak rozerwana blacha.
// Nowa siatka bierze material i mape swiatla sali, wiec szwu nie widac, a mapy nie trzeba wypiekac od nowa.
import * as THREE from 'three';

const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), jest = v => Math.max(0, Math.min(1, v));
const los = (x, y, z) => { const s = Math.sin(x * 127.1 + y * 311.7 + z * 74.7) * 43758.5453; return s - Math.floor(s); };
/** Gladki szum 0..1 w przestrzeni. */
export function szum3(x, y, z) {
  const i = Math.floor(x), j = Math.floor(y), k = Math.floor(z), w = t => t * t * (3 - 2 * t), a = w(x - i), b = w(y - j), c = w(z - k), q = (u, v, s) => los(i + u, j + v, k + s), m = (p, r, t) => p + (r - p) * t;
  return m(m(m(q(0, 0, 0), q(1, 0, 0), a), m(q(0, 1, 0), q(1, 1, 0), a), b), m(m(q(0, 0, 1), q(1, 0, 1), a), m(q(0, 1, 1), q(1, 1, 1), a), b), c);
}
/** Popycha prace zapisana jako generator: najwyzej `ms` milisekund naraz, zawsze choc jeden krok. Zwraca, czy skonczona. */
export const popchnij = (g, ms) => { const t = performance.now(); do { if (g.next().done) return true; } while (performance.now() - t < ms); return false; };
/** To samo dla sali, ktora ma `*_praca()`: przed wybuchem po kawalku, zeby obraz nie stanal, a gdy wybuch przyjdzie za wczesnie, reszta naraz. */
export function szykuj(o, ms) { if (o.gotowa) return; o.praca ??= o._praca(); if (popchnij(o.praca, ms)) { o.praca = null; o.gotowa = true; } }
// Wierzcholek w obrobce: polozenie, normalna, faktura, mapa, barwa, rodzaj.
const N = 18, POLA = [['position', 0, 3], ['normal', 3, 3], ['aUv', 6, 2], ['aMapa', 8, 2], ['aBarwa', 10, 4], ['aRodzaj', 14, 4]];

/**
 * Tnie trojkaty `t` (numery) geometrii `g`. `o.f(p)` to odleglosc od brzegu dziury, ujemna w srodku; `o.gnij(p, f)` zwraca, dokad
 * przesuwa sie punkt; `o.drobno` to dlugosc krawedzi przy samym brzegu, a `o.pas` zasieg odginania. Wynik: nowa geometria albo `null`.
 */
export function* tnij(g, t, o) {
  const A = POLA.map(([k]) => g.attributes[k]), I = g.index.array, out = POLA.map(() => []), idx = []; let n = 0; const p = V(), q = V(), e1 = V(), e2 = V(), drobno = o.drobno ?? 0.1, pas = o.pas ?? 1.2, spod = o.spod;
  const wez = i => { const v = new Float64Array(N); POLA.forEach(([, at, m], k) => { const a = A[k]; for (let r = 0; r < m; r++) v[at + r] = a.array[a.itemSize * i + r]; }); return v; }, F = v => o.f(p.set(v[0], v[1], v[2])), pol = (a, b) => { const v = new Float64Array(N); for (let i = 0; i < N; i++) v[i] = (a[i] + b[i]) / 2; for (let i = 14; i < 18; i++) v[i] = a[i]; return v; };
  const wstaw = (v, f, strona) => { // Punkt po odgieciu; normalna liczy sie z dwoch sasiednich przesuniec.
    q.set(v[3], v[4], v[5]).normalize(); const P = [v[0], v[1], v[2]]; if (o.gnij && f < pas) { e1.set(Math.abs(q.y) > 0.8 ? 1 : 0, Math.abs(q.y) > 0.8 ? 0 : 1, 0).cross(q).normalize(); e2.crossVectors(q, e1); const at = (a, b) => { const w = V(v[0] + e1.x * a + e2.x * b, v[1] + e1.y * a + e2.y * b, v[2] + e1.z * a + e2.z * b); return o.gnij(w.clone(), Math.max(o.f(w), 0), q) ?? w; }, h = 0.03, c = at(0, 0), a = at(h, 0).sub(c), b = at(0, h).sub(c); P[0] = c.x; P[1] = c.y; P[2] = c.z; const m = a.cross(b); if (m.lengthSq() > 1e-14) { if (m.dot(q) < 0) m.negate(); q.copy(m.normalize()); } }
    if (strona < 0) { for (let r = 0; r < 3; r++) P[r] -= q.getComponent(r) * 0.018; q.negate(); } out[0].push(...P); out[1].push(127 * q.x, 127 * q.y, 127 * q.z, 0); out[2].push(v[6], v[7]); out[3].push(v[8], v[9]); let c = [v[10], v[11], v[12], v[13]], s = [v[14], v[15], v[16], v[17]];
    if (strona < 0) { c = [...(spod ?? [46, 41, 38]), 0]; s = [s[0], 190, 60, 230]; } else if (o.kopec) { const k = o.kopec, x = 1 - (1 - k[0]) * (1 - jest(f / k[1])) ** 1.5; for (let r = 0; r < 3; r++) c[r] *= x; if (f < drobno * 0.45 && !k[2]) { c = [150, 146, 140, 0]; s = [s[0], 95, 220, 60]; } } out[4].push(...c); out[5].push(...s); return n++;
  };
  const daj = (a, b, c, fa, fb, fc, strona) => { const i = wstaw(a, fa, strona), j = wstaw(b, fb, strona), k = wstaw(c, fc, strona); strona < 0 ? idx.push(i, k, j) : idx.push(i, j, k); };
  const dlug = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]), dziel = (a, b, l) => { const f = o.f(p.set((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, (a[2] + b[2]) / 2)); return l > Math.max(drobno, 0.45 * Math.abs(f)); };
  const stos = [], tri = (...q) => stos.push(q), jeden = (a, b, c, d) => {
    const ab = dlug(a, b), bc = dlug(b, c), ca = dlug(c, a), r = Math.max(ab, bc, ca) * 0.62, f = o.f(p.set((a[0] + b[0] + c[0]) / 3, (a[1] + b[1] + c[1]) / 3, (a[2] + b[2] + c[2]) / 3)); if (f < -r - 0.1) return; if (f > r + pas) { daj(a, b, c, 9, 9, 9, 1); return; }
    const x = d < 12 && dziel(a, b, ab), y = d < 12 && dziel(b, c, bc), z = d < 12 && dziel(c, a, ca); if (!x && !y && !z) { if (f <= 0) return; const fa = F(a), fb = F(b), fc = F(c); daj(a, b, c, fa, fb, fc, 1); if (spod !== null && f < (o.grubo ?? 2)) daj(a, b, c, fa, fb, fc, -1); return; }
    const X = x && pol(a, b), Y = y && pol(b, c), Z = z && pol(c, a), D = d + 1; if (x && y && z) { tri(a, X, Z, D); tri(X, b, Y, D); tri(Z, Y, c, D); tri(X, Y, Z, D); } else if (x && y) { tri(X, b, Y, D); tri(a, X, Y, D); tri(a, Y, c, D); } else if (y && z) { tri(Y, c, Z, D); tri(b, Y, Z, D); tri(b, Z, a, D); } else if (z && x) { tri(Z, a, X, D); tri(c, Z, X, D); tri(c, X, b, D); } else if (x) { tri(a, X, c, D); tri(X, b, c, D); } else if (y) { tri(b, Y, a, D); tri(Y, c, a, D); } else { tri(c, Z, b, D); tri(Z, a, b, D); }
  };
  let ile = 0; for (const k of t) { tri(wez(I[3 * k]), wez(I[3 * k + 1]), wez(I[3 * k + 2]), 0); while (stos.length) { jeden(...stos.pop()); if (++ile % 48 === 0) yield; } } if (!idx.length) return null; yield;
  const G = new THREE.BufferGeometry(), T = [Float32Array, Int8Array, Float32Array, Uint16Array, Uint8Array, Uint8Array], S = [3, 4, 2, 2, 4, 4], norm = [false, true, false, true, true, false]; for (let i = 0; i < POLA.length; i++) { const z = out[i], a = new T[i](z.length); if (i === 1 || i === 4 || i === 5) { const lo = i === 1 ? -127 : 0, hi = i === 1 ? 127 : 255; for (let r = 0; r < z.length; r++) a[r] = Math.max(lo, Math.min(hi, Math.round(z[r]))); } else a.set(z); G.setAttribute(POLA[i][0], new THREE.BufferAttribute(a, S[i], norm[i])); yield; } G.setIndex(n > 65535 ? new THREE.BufferAttribute(new Uint32Array(idx), 1) : new THREE.BufferAttribute(new Uint16Array(idx), 1)); return G;
}

/** Dziura w sali. Powstaje schowana, zeby w chwili wybuchu nie bylo na co czekac; `pokaz` ja otwiera, a `cofnij` zamyka. */
export class Wyrwa {
  /** `o`: jak w `tnij`, a do tego `lo` i `hi`: prostopadloscian, poza ktorym nic sie nie zmienia. Z `zaraz = false` powstaje po kawalku, przez `krok`. */
  constructor(pokoj, o, zaraz = true) { this.pokoj = pokoj; this.czesci = []; this.otwarta = false; this.praca = this._tnij(o); if (zaraz) this.krok(1e9); }
  krok(ms) { if (this.praca && popchnij(this.praca, ms)) this.praca = null; return !this.praca; }
  *_tnij(o) {
    if (this.pokoj.styl && o.gnij) { const { gnij } = o; o = { ...o, gnij: (p, f, n) => { const a = p.clone(), k = jest(1.7 - 1.7 * f); return k ? a.lerp(gnij(p, f, n) ?? p, k) : a; } }; } // Duze scianki low-poly: dalej od dziury nic sie nie rusza, bo obok niedzielonego trojkata powstalaby szpara.
    const { pokoj } = this, box = new THREE.Box3(V(...o.lo), V(...o.hi)), t = new THREE.Box3(), a = V(); let naj = 0;
    for (const m of pokoj.siatki) {
      const g = m.geometry, I = g.index.array, P = g.attributes.position.array, B = g.attributes.aBarwa.array, zdejmij = [], tnie = []; for (const q of m.userData.list) {
        if (!q.box.intersectsBox(box)) continue; const [n0, n1, n2, n3] = q.n, do_ = q.at + n0 + n1 + n2 + n3; for (let k = q.at; k < do_; k++) {
          t.makeEmpty(); let sx = 0, sy = 0, sz = 0; for (let e = 0; e < 3; e++) { const i = 3 * I[3 * k + e]; t.expandByPoint(a.set(P[i], P[i + 1], P[i + 2])); sx += P[i]; sy += P[i + 1]; sz += P[i + 2]; } if (I[3 * k] === I[3 * k + 1] || !t.intersectsBox(box)) continue; const r = t.max.distanceTo(t.min) * 0.62, f = o.f(a.set(sx / 3, sy / 3, sz / 3)); if (f > r + (o.pas ?? 1.2)) continue;
          zdejmij.push(k); if (k < q.at + n0 + n1 || k >= q.at + n0 + n1 + n2) tnie.push(k); if (r > naj && f < 0) { naj = r; const i = 4 * I[3 * k]; this.barwa = [B[i], B[i + 1], B[i + 2]]; } } }
      if (!zdejmij.length) continue; yield; const nowa = yield* tnij(g, tnie, m.renderOrder ? { ...o, spod: null } : o), mesh = nowa && new THREE.Mesh(nowa, m.material); if (mesh) { mesh.frustumCulled = false; mesh.renderOrder = m.renderOrder; mesh.visible = false; pokoj.root.add(mesh); } this.czesci.push({ g, zdejmij: new Uint32Array(zdejmij), byly: zdejmij.map(k => [I[3 * k + 1], I[3 * k + 2]]), mesh }); yield;
    }
  }
  _zmien(v) { if (this.otwarta === v) return; this.krok(1e9); this.otwarta = v; for (const { g, zdejmij, byly, mesh } of this.czesci) { const x = g.index, I = x.array; let a = -1, b = -1; const odeslij = () => { if (a >= 0) x.addUpdateRange(3 * a, 3 * (b - a + 1)); }; zdejmij.forEach((k, i) => { I[3 * k + 1] = v ? I[3 * k] : byly[i][0]; I[3 * k + 2] = v ? I[3 * k] : byly[i][1]; if (a >= 0 && k - b < 400) b = k; else { odeslij(); a = b = k; } }); odeslij(); x.needsUpdate = true; if (mesh) mesh.visible = v; } this.pokoj.odbij?.(); }
  pokaz() { this._zmien(true); } cofnij() { this._zmien(false); }
  get trojkaty() { return this.czesci.reduce((a, c) => a + (c.mesh?.geometry.index.count ?? 0) / 3, 0); }
  dispose() { this.cofnij(); this.praca = null; for (const { mesh } of this.czesci) if (mesh) { mesh.removeFromParent(); mesh.geometry.dispose(); } this.czesci = []; }
}
