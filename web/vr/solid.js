// Budowanie bryl: wszystkie sciany, zbiorniki i rury trafiaja do jednej siatki, wiec rysuja sie jednym wywolaniem.
// Kazda bryla jest zamknieta i ma prawdziwa grubosc. Dzieki temu przekroj powstaje w cieniowaniu: gdzie plaszczyzna
// odcina przod, widac tylne sciany bryly, a te maluje sie jako plaskie, pelne czolo ciecia.
import * as THREE from 'three';
import { K } from './styl.js';

export const TAU = Math.PI * 2;
/** Co razem sie przecina. `none` samo z siebie nie przecina sie nigdy, a stropy (`floor`, w obudowie `base`) ida za sciana, ale zostaja pod maszynami. */
export const GROUP = { walls: 0, containment: 1, vessel: 2, gear: 3, pipes: 4, none: 5, floor: 6, base: 7, slab: 8 };
/** Faktury; kolejnosc jak w `look.js`. */
export const TEX = { smooth: 0, concrete: 1, siding: 2, steel: 3, grass: 4, asphalt: 5, soil: 6, wood: 7, roof: 8, graphite: 9, floor: 10, brick: 11, gravel: 12 };

/** Farba: barwa i material bryly. */
export function paint(color, o = {}) {
  if (K) [color, o] = K.farba(color, o);
  const c = typeof color === 'number' ? [(color >> 16) & 255, (color >> 8) & 255, color & 255] : color;
  return { c, glow: Math.round(255 * (o.glow ?? 0)), k: [Math.round(255 * (o.rough ?? 0.6)), Math.round(255 * (o.metal ?? 0)), o.tex ?? 0, o.group ?? GROUP.none], scale: o.scale ?? 1 };
}
export const w = (f, group) => ({ ...f, k: [f.k[0], f.k[1], f.k[2], group] });

const V = (x, y, z) => [x, y, z];
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const len = a => Math.hypot(a[0], a[1], a[2]);
const unit = a => { const l = len(a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
export const vec = { V, sub, add, dot, cross, len, unit };

/** Uklad, w ktorym `d` jest osia. */
function frame(d) {
  const t = unit(d);
  const a = Math.abs(t[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
  const u = unit(cross(a, t));
  return [u, cross(t, u), t];
}

/** Ile bokow wystarcza okregowi o promieniu `r`, zeby krawedz odbiegala od niego najwyzej o jednostke rysunku. */
const enough = r => Math.max(6, Math.ceil(Math.PI / Math.acos(1 - 0.9 / Math.max(r, 1.8))));
/** Numery 0..n co mniej wiecej `k`, zawsze z pierwszym i ostatnim. */
const every = (n, k) => { const m = Math.max(1, Math.round(n / k)); return Array.from({ length: m + 1 }, (_, i) => Math.round(n * i / m)); };
/** Do czego sluzy trojkat: zawsze, tylko z bliska, zamiast tamtych z daleka, drobiazg znikajacy, gdy robi sie cienszy od piksela. */
export const USE = { near: 0, always: 1, far: 2, tiny: 3 };

export class Solid {
  constructor() {
    this.n = 0;
    this.m = 0;
    this.place = new Float32Array(3 << 15);
    this.normal = new Int8Array(4 << 15);
    this.uv = new Float32Array(2 << 15);
    this.tint = new Uint8Array(4 << 15);
    this.skin = new Uint8Array(4 << 15);
    this.tris = new Uint32Array(3 << 16);
    this.use = new Uint8Array(1 << 16); this.now_ = USE.always;
    // Platy: trojkaty z bliska i ten, ktory zastepuje je z daleka, musza trafic do jednego kawalka, inaczej miedzy kawalkami robia sie dziury.
    this.patch = new Uint32Array(1 << 16); this.spots = [null]; this.spot = 0;
    // Kawalki, ktore maja swoj los: ida za cudzym cieciem albo rozlatuja sie w wybuchu. Zero to zwykla bryla.
    this.part = new Uint16Array(1 << 15); this.parts = [null]; this.fate = null; this.busy = false;
  }
  /** Wszystko, co powstanie w `f`, dostaje los `o`: host (grupa, za ktora idzie), whole (znika w calosci), edge (przy jakim cieciu znika, gdy nie przy pierwszym dotknieciu), keep (nie jest drobiazgiem), wreck (ktory wybuch) i to, dokad leci. */
  with(o, f) { const was = this.fate; this.fate = o && { ...was, ...o }; try { f(); } finally { this.fate = was; } }
  /** Bryly z `f` trafiaja do wlasnych kawalkow o nazwie `k`, wiec mozna ich czasem nie rysowac (`Chunks.bez`). */
  osobno(k, f) { const a = this.m; f(); (this.wydzielone ??= []).push([a, this.m, k]); }
  /** Jedna bryla: od niej liczy sie srodek obrotu, a bardzo cienka staje sie drobiazgiem. */
  one(f) {
    if (this.busy) return f();
    const v = this.n, t = this.m; this.busy = true; try { f(); } finally { this.busy = false; }
    if (this.n === v) return;
    const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; for (let i = 3 * v; i < 3 * this.n; i++) { const k = i % 3, q = this.place[i]; if (q < lo[k]) lo[k] = q; if (q > hi[k]) hi[k] = q; }
    const e = [0, 1, 2].map(k => hi[k] - lo[k]).sort((a, b) => a - b); const F = this.fate; if (e[1] < 3.2 && this.m - t <= 24 && !F?.keep) this.use.fill(USE.tiny, t, this.m);
    const g = this.skin[4 * v + 3], drop = F?.edge !== undefined; if (!F || (F.host === undefined && !F.whole && !F.wreck) || (!F.wreck && !drop && g !== GROUP.none)) return;
    const same = !F.wreck && !F.whole; let id = same && this.shared?.[F.host];
    if (!id) { id = this.parts.push({ ...F, host: drop && g !== GROUP.none ? g : F.host, lo, hi }) - 1; if (same) (this.shared ??= {})[F.host] = id; }
    this.part.fill(id, v, this.n);
  }
  _grow() {
    for (const k of ['place', 'normal', 'uv', 'tint', 'skin', 'part']) { const a = this[k]; const b = new a.constructor(a.length * 2); b.set(a); this[k] = b; }
  }
  vertex(p, n, u, v, f) {
    const i = this.n++;
    if (3 * i + 3 > this.place.length) this._grow();
    this.place.set(p, 3 * i);
    this.normal[4 * i] = Math.round(127 * n[0]); this.normal[4 * i + 1] = Math.round(127 * n[1]); this.normal[4 * i + 2] = Math.round(127 * n[2]);
    this.uv[2 * i] = u * f.scale; this.uv[2 * i + 1] = v * f.scale;
    const b = 4 * i, c = this.tint, s = this.skin;
    c[b] = f.c[0]; c[b + 1] = f.c[1]; c[b + 2] = f.c[2]; c[b + 3] = f.glow;
    s[b] = f.k[0]; s[b + 1] = f.k[1]; s[b + 2] = f.k[2]; s[b + 3] = f.k[3];
    return i;
  }
  tri(a, b, c) {
    if (3 * this.m + 3 > this.tris.length) { const t = new Uint32Array(this.tris.length * 2); t.set(this.tris); this.tris = t; const u = new Uint8Array(this.use.length * 2); u.set(this.use); this.use = u; const q = new Uint32Array(this.patch.length * 2); q.set(this.patch); this.patch = q; }
    this.use[this.m] = this.now_; this.patch[this.m] = this.spot; const o = 3 * this.m++;
    this.tris[o] = a; this.tris[o + 1] = b; this.tris[o + 2] = c;
  }
  _p(i) { return [this.place[3 * i], this.place[3 * i + 1], this.place[3 * i + 2]]; }
  _n(i) { return [this.normal[4 * i], this.normal[4 * i + 1], this.normal[4 * i + 2]]; }
  /** Trojkat odwrocony tak, zeby patrzyl w strone swoich normalnych. */
  face(a, b, c) {
    const [p, q, r] = [this._p(a), this._p(b), this._p(c)];
    const n = cross(sub(q, p), sub(r, p));
    const s = dot(n, add(add(this._n(a), this._n(b)), this._n(c)));
    if (Math.abs(s) < 1e-9 && len(n) < 1e-9) return;
    if (s >= 0) this.tri(a, b, c); else this.tri(a, c, b);
  }
  quad(a, b, c, d) { this.face(a, b, c); this.face(a, c, d); }
  /** Siatka oczek na wierzcholkach `at(wiersz, kolumna)`: gesta z bliska, a z daleka tylko wskazane wiersze i kolumny. */
  _grid(at, rows, cols, R, C) {
    const eye = (j, i, J, I) => this.quad(at(j, i), at(j, I), at(J, I), at(J, i)), less = (R && R.length <= rows) || (C && C.length <= cols);
    if (!less) return this._as(USE.always, () => { for (let j = 0; j < rows; j++) for (let i = 0; i < cols; i++) eye(j, i, j + 1, i + 1); });
    R ??= every(rows, 1); C ??= every(cols, 1);
    for (let b = 0; b + 1 < R.length; b++) for (let a = 0; a + 1 < C.length; a++) {
      const s = this._spot(at(R[b], C[a]), at(R[b + 1], C[a + 1])); this._as(USE.far, () => eye(R[b], C[a], R[b + 1], C[a + 1]), s);
      this._as(USE.near, () => { for (let j = R[b]; j < R[b + 1]; j++) for (let i = C[a]; i < C[a + 1]; i++) eye(j, i, j + 1, i + 1); }, s);
    }
  }
  _as(k, f, spot = 0) { const was = this.now_, s = this.spot; this.now_ = k; this.spot = spot; f(); this.now_ = was; this.spot = s; }
  /** Nowy plat o srodku w polowie drogi miedzy wierzcholkami `a` i `b`. */
  _spot(a, b) { return this.spots.push(add(this._p(a), sub(this._p(b), this._p(a)), 0.5)) - 1; }

  /** Prostokat z siatka oczek nie wiekszych niz `step`: gesta siatka lepiej niesie wypieczony cien. */
  sheet(o, u, v, n, f, step = 1e9, uv = [0, 0]) {
    const lu = len(u), lv = len(v), nu = Math.max(1, Math.ceil(lu / step)), nv = Math.max(1, Math.ceil(lv / step));
    const z = this.n;
    for (let j = 0; j <= nv; j++) for (let i = 0; i <= nu; i++) this.vertex(add(add(o, u, i / nu), v, j / nv), n, uv[0] + lu * i / nu, uv[1] + lv * j / nv, f);
    this._grid((j, i) => z + j * (nu + 1) + i, nv, nu, every(nv, 2.6), every(nu, 2.6));
  }
  /** Prostopadloscian od `a` do `b`. `bevel` scina krawedzie, `step` zageszcza siatke. */
  box(a, b, f, o = {}) {
    const lo = [0, 1, 2].map(i => Math.min(a[i], b[i])), hi = [0, 1, 2].map(i => Math.max(a[i], b[i]));
    const bevel = Math.min(K ? 0 : o.bevel ?? 0, ...[0, 1, 2].map(i => (hi[i] - lo[i]) / 2.2));
    if (bevel > 0) return this._beveled(lo, hi, bevel, f, o);
    for (let i = 0; i < 3; i++) for (const s of [-1, 1]) {
      const [j, k] = [(i + 1) % 3, (i + 2) % 3];
      const p = [...lo], u = [0, 0, 0], v = [0, 0, 0], n = [0, 0, 0];
      if (s > 0) p[i] = hi[i];
      // Na scianach pionowych v idzie w gore, zeby pasy blachy staly pionowo.
      const [e, g] = i === 1 ? [0, 2] : j === 1 ? [k, j] : [j, k];
      u[e] = hi[e] - lo[e]; v[g] = hi[g] - lo[g]; n[i] = s;
      this.sheet(p, u, v, n, o.paints?.[i * 2 + (s > 0 ? 1 : 0)] ?? f, o.step, [p[e], p[g]]);
    }
  }
  _beveled(lo, hi, z, f, o) {
    const id = [];
    for (let c = 0; c < 8; c++) {
      const s = [c & 1 ? 1 : -1, c & 2 ? 1 : -1, c & 4 ? 1 : -1];
      id.push([0, 1, 2].map(i => {
        const p = [0, 1, 2].map(k => { const e = s[k] > 0 ? hi[k] : lo[k]; return k === i ? e : e - s[k] * z; });
        const n = [0, 0, 0]; n[i] = s[i];
        const [e, g] = i === 1 ? [0, 2] : i === 0 ? [2, 1] : [0, 1];
        return this.vertex(p, n, p[e], p[g], f);
      }));
    }
    for (let i = 0; i < 3; i++) for (const s of [0, 1]) {
      const [j, k] = [(i + 1) % 3, (i + 2) % 3];
      const c = (a, b) => (s << i) | (a << j) | (b << k);
      this.quad(id[c(0, 0)][i], id[c(1, 0)][i], id[c(1, 1)][i], id[c(0, 1)][i]);
      // Krawedz rownolegla do osi i, miedzy scianami j i k.
      for (const t of [0, 1]) { const q = a => (s << j) | (t << k) | (a << i); this.quad(id[q(0)][j], id[q(1)][j], id[q(1)][k], id[q(0)][k]); }
    }
    for (let c = 0; c < 8; c++) this.face(...id[c]);
  }

  /**
   * Bryla obrotowa z zamknietego obrysu [[promien, wysokosc], ...].
   * o.axis: 'y' (stoi), 'x' albo 'z'; o.o: punkt zerowy; o.n: ile bokow; o.step: dlugosc oczek wzdluz obrysu.
   */
  revolve(loop, f, o = {}) {
    let p = loop.filter((q, i) => { const r = loop[(i + 1) % loop.length]; return Math.hypot(q[0] - r[0], q[1] - r[1]) > 1e-4; });
    let area = 0;
    p.forEach((q, i) => { const r = p[(i + 1) % p.length]; area += q[0] * r[1] - r[0] * q[1]; });
    if (area < 0) p = p.reverse();
    const n = o.n ?? 32, at = o.o ?? [0, 0, 0], axis = o.axis ?? 'y', step = o.step ?? 1e9, sharp = Math.cos((o.crease ?? 38) * Math.PI / 180);
    const m = p.length, wn = p.map((q, i) => { const r = p[(i + 1) % m]; const d = [r[0] - q[0], r[1] - q[1]], l = Math.hypot(...d); return [d[1] / l, -d[0] / l, l]; });
    const na = (r, h, s, c) => axis === 'y' ? [at[0] + r * c, at[1] + h, at[2] + r * s] : axis === 'x' ? [at[0] + h, at[1] + r * c, at[2] + r * s] : [at[0] + r * c, at[1] + r * s, at[2] + h];
    const nn = (r, h, s, c) => axis === 'y' ? [r * c, h, r * s] : axis === 'x' ? [h, r * c, r * s] : [r * c, r * s, h];
    let path = 0; const strips = [], turns = every(n, n / Math.min(n, enough(Math.max(...p.map(q => q[0])))));
    for (let i = 0; i < m; i++) {
      const a = p[i], b = p[(i + 1) % m], e = wn[i], L = e[2];
      const blend = k => { const q = wn[(k + m) % m]; if (q[0] * e[0] + q[1] * e[1] < sharp) return e; const s = [q[0] + e[0], q[1] + e[1]], l = Math.hypot(...s); return [s[0] / l, s[1] / l]; };
      const n0 = blend(i - 1), n1 = blend(i + 1);
      const ff = o.paints?.(i, a, b, e) ?? f;
      if (a[0] < 1e-4 && b[0] < 1e-4) { path += L; continue; }
      const parts = Math.max(1, Math.ceil(L / step)), z = this.n, R = Math.max(a[0], b[0]);
      for (let j = 0; j <= parts; j++) {
        const t = j / parts, r = a[0] + (b[0] - a[0]) * t, h = a[1] + (b[1] - a[1]) * t;
        let nr = n0[0] + (n1[0] - n0[0]) * t, nh = n0[1] + (n1[1] - n0[1]) * t; const l = Math.hypot(nr, nh) || 1; nr /= l; nh /= l;
        for (let k = 0; k <= n; k++) {
          const u = TAU * k / n, s = Math.sin(u), c = Math.cos(u);
          this.vertex(na(r, h, s, c), nn(nr, nh, s, c), Math.abs(e[1]) > 0.9 ? r * c : u * R, Math.abs(e[1]) > 0.9 ? r * s : axis === 'y' ? h : path + L * t, ff);
        }
      }
      strips.push({ z, parts, a, b, L, ff, smooth: n0 !== e }); path += L;
    }
    // Z daleka kilka krotkich odcinkow zaokraglenia zastepuje jeden, jesli prawie nie widac roznicy.
    const join = []; let group = null;
    for (const q of strips) {
      const l = group && Math.hypot(q.b[0] - group[0].a[0], q.b[1] - group[0].a[1]), off = r => Math.abs((r[0] - group[0].a[0]) * (q.b[1] - group[0].a[1]) - (r[1] - group[0].a[1]) * (q.b[0] - group[0].a[0])) / l;
      if (group && q.smooth && q.ff === group[0].ff && group.at(-1).b === q.a && l > 1 && l < 70 && group.every(g => off(g.b) < 0.9)) group.push(q); else join.push(group = [q]);
    }
    for (const g of join) {
      const last = g.at(-1), at = q => (j, k) => q.z + j * (n + 1) + k, rows = every(last.parts, 2.6);
      if (g.length === 1) { this._grid(at(last), last.parts, n, rows, turns); continue; }
      for (let u = 0; u + 1 < turns.length; u++) {
        const [a, b] = [turns[u], turns[u + 1]], s = this._spot(at(g[0])(0, a), at(last)(last.parts, b)); this._as(USE.far, () => this.quad(at(g[0])(0, a), at(g[0])(0, b), at(last)(last.parts, b), at(last)(last.parts, a)), s);
        this._as(USE.near, () => { for (const q of g) for (let j = 0; j < q.parts; j++) for (let k = a; k < b; k++) this.quad(at(q)(j, k), at(q)(j, k + 1), at(q)(j + 1, k + 1), at(q)(j + 1, k)); }, s);
      }
    }
  }
  /** Pelny walec albo stozek miedzy dwoma punktami. */
  cyl(a, b, r0, f, o = {}) {
    const r1 = o.r1 ?? r0, n = o.n ?? 12, d = sub(b, a), L = len(d);
    if (L < 1e-4) return;
    const [u, v, t] = frame(d), k = (r0 - r1) / L, s = Math.hypot(1, k);
    const z = this.n;
    for (let j = 0; j < 2; j++) for (let i = 0; i <= n; i++) {
      const q = TAU * i / n, e = add(add([0, 0, 0], u, Math.cos(q)), v, Math.sin(q)), r = j ? r1 : r0;
      this.vertex(add(add(a, t, L * j), e, r), unit(add(e, t, k / s)), q * Math.max(r0, r1), L * j, f);
    }
    const C = every(n, n / Math.min(n, enough(Math.max(r0, r1)))), less = C.length <= n; this._grid((j, i) => z + j * (n + 1) + i, 1, n, null, C);
    if (o.open) return;
    for (const [c, r, h] of [[a, r0, -1], [b, r1, 1]]) {
      if (r < 1e-4) continue;
      const y = this.n, m = [t[0] * h, t[1] * h, t[2] * h];
      for (let i = 0; i < n; i++) { const q = TAU * i / n; this.vertex(add(add(c, u, r * Math.cos(q)), v, r * Math.sin(q)), m, r * Math.cos(q), r * Math.sin(q), f); }
      const s = less ? this._spot(y, y + (n >> 1)) : 0; this._as(less ? USE.near : USE.always, () => { for (let i = 1; i < n - 1; i++) this.face(y, y + i, y + i + 1); }, s);
      if (less) this._as(USE.far, () => { for (let i = 1; i + 2 < C.length; i++) this.face(y, y + C[i], y + C[i + 1]); }, s);
    }
  }
  /** Belka o przekroju w na h miedzy punktami. */
  bar(a, b, wide, f, tall = wide) {
    const d = sub(b, a), L = len(d);
    if (L < 1e-4) return;
    const [u, v, t] = frame(d);
    const id = [];
    for (let c = 0; c < 8; c++) id.push(add(add(add(a, t, c & 4 ? L : 0), u, (c & 1 ? 0.5 : -0.5) * wide), v, (c & 2 ? 0.5 : -0.5) * tall));
    const axis = [[u, 1], [v, 2], [t, 4]];
    axis.forEach(([e, bit], i) => {
      const [p, q] = [axis[(i + 1) % 3][1], axis[(i + 2) % 3][1]];
      for (const s of [0, 1]) {
        if (i === 2 && f.noEnds) continue;
        const nn = s ? e : [-e[0], -e[1], -e[2]], k = s * bit;
        const r = [k, k | p, k | p | q, k | q].map((c, j) => this.vertex(id[c], nn, j === 1 || j === 2 ? L : 0, j > 1 ? wide : 0, f));
        this.quad(...r);
      }
    });
  }
  /** Kula albo elipsoida. */
  ball(c, r, f, o = {}) {
    const n = o.n ?? 12, m = o.m ?? Math.max(4, n >> 1), k = o.k ?? [1, 1, 1], z = this.n;
    for (let j = 0; j <= m; j++) for (let i = 0; i <= n; i++) {
      const a = Math.PI * j / m, b = TAU * i / n, e = [Math.sin(a) * Math.cos(b), Math.cos(a), Math.sin(a) * Math.sin(b)];
      this.vertex([c[0] + r * k[0] * e[0], c[1] + r * k[1] * e[1], c[2] + r * k[2] * e[2]], unit([e[0] / k[0], e[1] / k[1], e[2] / k[2]]), b * r, a * r, f);
    }
    this._grid((j, i) => z + j * (n + 1) + i, m, n, every(m, m / Math.min(m, Math.max(4, enough(r) / 2))), every(n, n / Math.min(n, enough(r))));
  }
  /** Rura wzdluz drogi z `path()`: pelna bryla, bo wnetrze przekroju rysuje osobno woda. */
  tube(way, r, f, o = {}) {
    const n = o.n ?? 12, z = this.n, P = way.p;
    let u = frame(way.t[0])[0];
    P.forEach((p, j) => {
      // W scietym kolanie (`sciete`) przekroj to rzut rury na plaszczyzne ciecia, a dalej idzie ta sama rama, tylko obrocona.
      const n_ = way.t[j], m = way.m?.[j], t = m ? m.a : n_;
      u = unit(add(u, t, -dot(u, t)));
      const v = cross(t, u);
      for (let i = 0; i <= n; i++) { const q = TAU * i / n, e = add(add([0, 0, 0], u, Math.cos(q)), v, Math.sin(q)); this.vertex(add(p, m ? add(e, t, -dot(e, n_) / dot(t, n_)) : e, m ? 1.03 * r : r), e, q * r, way.s[j], f); }
      if (m) u = add(u, add(m.a, m.b), -dot(m.b, u) / (1 + dot(m.a, m.b)));
    });
    // Na prostych odcinkach wystarczy koniec i poczatek, a w kolanku co drugi punkt.
    const R = [0]; for (let j = 1, a = 0; j + 1 < P.length; j++) { const l = dot(way.t[a], way.t[j]), k = len(cross(sub(P[j + 1], P[a]), sub(P[j], P[a]))) / (len(sub(P[j + 1], P[a])) || 1); if (k > 0.9 || l < 0.8) { R.push(j); a = j; } } R.push(P.length - 1);
    this._grid((j, i) => z + j * (n + 1) + i, P.length - 1, n, R, every(n, n / Math.min(n, enough(r))));
    for (const [j, h] of [[0, -1], [P.length - 1, 1]]) {
      const y = this.n, m = way.t[j].map(v => v * h), b = z + j * (n + 1);
      for (let i = 0; i < n; i++) this.vertex(this._p(b + i), m, 0, 0, f);
      for (let i = 1; i < n - 1; i++) this.face(y, y + i, y + i + 1);
    }
  }
  /** Graniastoslup z obrysu w plaszczyznie x-y, od z0 do z1. */
  prism(loop, z0, z1, f, o = {}) {
    let p = loop;
    if (THREE.ShapeUtils.area(p.map(q => ({ x: q[0], y: q[1] }))) < 0) p = [...p].reverse();
    const T = THREE.ShapeUtils.triangulateShape(p.map(q => new THREE.Vector2(...q)), []);
    const na = o.axis === 'x' ? (x, y, z) => [z, y, -x] : (x, y, z) => [x, y, z];
    const nn = na;
    for (const [z, s] of [[Math.min(z0, z1), -1], [Math.max(z0, z1), 1]]) {
      const b = this.n;
      for (const q of p) this.vertex(na(q[0], q[1], z), nn(0, 0, s), q[0], q[1], f);
      for (const t of T) this.face(b + t[0], b + t[1], b + t[2]);
    }
    p.forEach((q, i) => {
      const r = p[(i + 1) % p.length], d = [r[0] - q[0], r[1] - q[1]], l = Math.hypot(...d);
      if (l < 1e-5) return;
      const e = nn(d[1] / l, -d[0] / l, 0);
      const id = [[q, z0, 0], [r, z0, l], [r, z1, l], [q, z1, 0]].map(([a, z, u]) => this.vertex(na(a[0], a[1], z), e, z, o.along ? u : a[1], f));
      this.quad(...id);
    });
  }
  /** Tuleja wzdluz osi z o dowolnym obrysie: `out` i `into` maja po tyle samo punktow [x, y]. Boki sa gladkie, a konce otwarte. */
  sleeve(out, into, z0, z1, f, fi, step = 40) {
    const n = out.length, m = Math.max(1, Math.ceil((z1 - z0) / step));
    const side = (l, k, f) => { // k = 1 na zewnatrz, -1 do srodka.
      const z = this.n, area = l.reduce((a, p, i) => a + p[0] * l[(i + 1) % n][1] - l[(i + 1) % n][0] * p[1], 0), e = Math.sign(area) * k; let u = 0;
      for (let j = 0; j <= m; j++) { u = 0; for (let i = 0; i <= n; i++) { const p = l[i % n], a = l[(i + n - 1) % n], b = l[(i + 1) % n], d = [b[0] - a[0], b[1] - a[1]], h = Math.hypot(...d); this.vertex([p[0], p[1], z0 + (z1 - z0) * j / m], [e * d[1] / h, -e * d[0] / h, 0], u, (z1 - z0) * j / m, f); u += Math.hypot(b[0] - p[0], b[1] - p[1]); } }
      this._grid((j, i) => z + j * (n + 1) + i, m, n, every(m, 2.6), every(n, n / Math.min(n, 12)));
    };
    side(out, 1, f); side(into, -1, fi);
    for (const [z, s] of [[z0, -1], [z1, 1]]) { const b = this.n; for (let i = 0; i <= n; i++) for (const l of [out, into]) this.vertex([l[i % n][0], l[i % n][1], z], [0, 0, s], l[i % n][0], l[i % n][1], f); for (let i = 0; i < n; i++) this.quad(b + 2 * i, b + 2 * i + 1, b + 2 * i + 3, b + 2 * i + 2); }
  }
  /** Skrzynia z grubymi scianami; `without` to lista pominietych scian: '+y' znaczy bez dachu. */
  crate(a, b, g, f, o = {}) {
    const [x0, y0, z0] = a, [x1, y1, z1] = b, without = o.without ?? [], k = { step: o.step };
    if (!without.includes('-y')) this.box([x0, y0, z0], [x1, y0 + g, z1], o.bottom ?? f, k);
    if (!without.includes('+y')) this.box([x0, y1 - g, z0], [x1, y1, z1], f, k);
    // Szpara miedzy scianami jest niewidoczna, a bez niej wspolna plaszczyzna dwoch bryl migocze na czole ciecia.
    const e = 0.1, lo = without.includes('-y') ? y0 : y0 + g + e, hi = without.includes('+y') ? y1 : y1 - g - e;
    this.box([x0, lo, z0], [x0 + g, hi, z1], f, k);
    this.box([x1 - g, lo, z0], [x1, hi, z1], f, k);
    this.box([x0 + g + e, lo, z0], [x1 - g - e, hi, z0 + g], f, k);
    this.box([x0 + g + e, lo, z1 - g], [x1 - g - e, hi, z1], f, k);
  }

  /**
   * Dzieli siatke na kawalki: kostki przestrzeni, osobno dla kazdej grupy ciecia. Klatka rysuje tylko te, ktore widac, od
   * najblizszej, a w kazdej wybiera, czy z bliska, czy z daleka. `klucz(srodek, wierzcholek)` moze dzielic dalej. W kawalku leza po kolei: z bliska, zawsze, z daleka, drobiazgi.
   */
  chunks(cell = 170, klucz) {
    const { m, tris, place, skin, use } = this, mid = new Float32Array(3 * m), all = new Map(), wydz = this.wydzielone ?? [];
    for (let t = 0; t < m; t++) {
      const v = [3 * tris[3 * t], 3 * tris[3 * t + 1], 3 * tris[3 * t + 2]], c = this.spots[this.patch[t]] ?? [0, 1, 2].map(a => (place[v[0] + a] + place[v[1] + a] + place[v[2] + a]) / 3); mid.set(c, 3 * t);
      const osobno = wydz.find(o => t >= o[0] && t < o[1])?.[2], id = v[0] / 3, z = c[2] < -120 ? 0 : c[2] < 0 ? 1 : c[2] < 120 ? 2 : 3, p = this.part[id], k = (Math.floor(c[0] / cell) + 64) + 128 * Math.min(7, Math.max(0, Math.floor(c[1] / 220) + 1)) + 1024 * z + 4096 * skin[4 * id + 3] + 32768 * (p ? (this.parts[p].wreck ?? 0) + (this.parts[p].hidden ? 8 : 0) : 0) + (osobno ? 1048576 : 0) + (klucz ? 2097152 * klucz(c, id) : 0);
      let q = all.get(k); if (!q) all.set(k, q = { group: skin[4 * id + 3], lo: [1e9, 1e9, 1e9], hi: [-1e9, -1e9, -1e9], n: [0, 0, 0, 0], list: [], wreck: p && this.parts[p].wreck || 0, hidden: !!(p && this.parts[p].hidden), osobno });
      q.n[use[t]]++; q.list.push(t); for (const i of v) for (let a = 0; a < 3; a++) { const e = place[i + a]; if (e < q.lo[a]) q.lo[a] = e; if (e > q.hi[a]) q.hi[a] = e; }
    }
    const index = new Uint32Array(3 * m); let at = 0;
    for (const q of all.values()) {
      q.at = at; q.list.sort((a, b) => use[a] - use[b] || mid[3 * b + 2] - mid[3 * a + 2]);
      for (const t of q.list) { index[3 * at] = tris[3 * t]; index[3 * at + 1] = tris[3 * t + 1]; index[3 * at + 2] = tris[3 * t + 2]; at++; }
      delete q.list;
    }
    return { index, list: [...all.values()] };
  }
  geometry(index) {
    const g = new THREE.BufferGeometry(), n = this.n;
    g.setAttribute('position', new THREE.BufferAttribute(this.place.slice(0, 3 * n), 3));
    g.setAttribute('normal', new THREE.BufferAttribute(this.normal.slice(0, 4 * n), 4, true));
    g.setAttribute('aUv', new THREE.BufferAttribute(this.uv.slice(0, 2 * n), 2));
    g.setAttribute('aTint', new THREE.BufferAttribute(this.tint.slice(0, 4 * n), 4, true));
    g.setAttribute('aSkin', new THREE.BufferAttribute(this.skin.slice(0, 4 * n), 4));
    g.setAttribute('aPart', new THREE.BufferAttribute(this.part.slice(0, n), 1));
    // Bez podzialu na kawalki zostaja trojkaty, ktore ogladaja sie z bliska.
    if (!index) { const l = []; for (let t = 0; t < this.m; t++) if (this.use[t] !== USE.far) l.push(this.tris[3 * t], this.tris[3 * t + 1], this.tris[3 * t + 2]); index = n > 65535 ? new Uint32Array(l) : new Uint16Array(l); }
    g.setIndex(new THREE.BufferAttribute(index, 1));
    return g;
  }
}
for (const k of ['sheet', 'box', 'revolve', 'cyl', 'bar', 'ball', 'tube', 'prism', 'sleeve']) { const f = Solid.prototype[k]; Solid.prototype[k] = function (...a) { K?.oszczednie(k, a); if (this.busy) f.apply(this, a); else this.one(() => f.apply(this, a)); }; }

/** Obrys walca z zaokraglonymi koncami: od osi na dole do osi na gorze. `r` to promien rogow. */
export function half(R, y0, y1, r, n = 8) {
  r = Math.min(r, R, (y1 - y0) / 2);
  const p = [[0, y0]];
  if (r < 0.5) return [[0, y0], [R, y0], [R, y1], [0, y1]];
  for (let i = 0; i <= n; i++) { const a = Math.PI / 2 * i / n; p.push([R - r + r * Math.sin(a), y0 + r - r * Math.cos(a)]); }
  for (let i = 0; i <= n; i++) { const a = Math.PI / 2 * i / n; p.push([R - r + r * Math.cos(a), y1 - r + r * Math.sin(a)]); }
  p.push([0, y1]);
  return p;
}
/** Pusty zbiornik o scianie `g`: zamkniety obrys do `revolve`. */
export function vessel(R, y0, y1, r, g, n = 8) {
  return [...half(R, y0, y1, r, n), ...half(R - g, y0 + g, y1 - g, Math.max(r - g, 0), n).reverse()];
}
/** Pierscien o prostokatnym przekroju. */
export const ring = (r0, r1, y0, y1) => [[r0, y0], [r1, y0], [r1, y1], [r0, y1]];

/**
 * Droga rury: punkty, styczne i odleglosc od poczatku, z okraglymi kolankami jak w grze (`scene::bends`).
 * Do odleglosci liczy sie tylko droga w plaszczyznie rysunku: tak mierzy ja model.
 */
/** Droga rury o promieniu `R`, w ktorej kolana ciasniejsze niz ona sama i te tuz przy koncu sa sciete pod katem: inaczej rura zwezalaby sie na luku w szpic albo skrecala juz w kolnierzu. */
export function sciete(way, R) {
  const { p, t, s } = way, o = { ...way, p: [], t: [], s: [], m: [] }, daj = (a, b, c, m) => { o.p.push(a); o.t.push(b); o.s.push(c); o.m.push(m); };
  for (let a = 0; a < p.length; a++) {
    let b = a; while (b + 1 < p.length && dot(t[b], t[b + 1]) < 0.9995) b++; const c = dot(t[a], t[b]), half = Math.sqrt((1 + c) / 2), brzeg = Math.min(s[a] - s[0], s.at(-1) - s[b]) < 26, L = b > a ? len(sub(p[b], p[a])) / (2 * half) : 0;
    if (c > 0.8 || c < -0.2 || !brzeg && L / Math.sqrt((1 - c) / (1 + c)) > R + 2) { daj(p[a], t[a], s[a]); continue; }
    if (a === 0) daj(p[a], t[a], s[a]); daj(add(p[a], t[a], L), unit(add(t[a], t[b])), (s[a] + s[b]) / 2, { a: t[a], b: t[b] }); if (b === p.length - 1) daj(p[b], t[b], s[b]); a = b;
  }
  return o;
}
export function path(pts, dia, o = {}) {
  const p = [], t = [], s = [];
  let sum = 0, flat = 0;
  const n = pts.length, long = i => len(sub(pts[i + 1], pts[i]));
  const bend = j => {
    if (j <= 0 || j >= n - 1) return 0;
    const place = (k, end) => long(k) * (end ? 1 : 0.5);
    return Math.min(o.arc ?? dia * 0.5 + 9, place(j - 1, j === 1), place(j, j === n - 2));
  };
  const push = (q, e) => {
    if (p.length) { const l = p[p.length - 1]; flat += Math.hypot(q[0] - l[0], q[1] - l[1]); sum += len(sub(q, l)); }
    p.push(q); t.push(e); s.push(flat);
  };
  for (let k = 0; k < n - 1; k++) {
    const a = pts[k], b = pts[k + 1], L = long(k), d = unit(sub(b, a)), r0 = bend(k), r1 = bend(k + 1);
    if (L - r0 - r1 > 0.01 || k === 0) {
      const A = add(a, d, r0), B = add(b, d, -r1), parts = Math.max(1, Math.ceil((L - r0 - r1) / (o.step ?? 60)));
      for (let i = p.length && r0 > 0 ? 1 : 0; i <= parts; i++) push(add(A, sub(B, A), i / parts), d);
    }
    if (r1 > 0) {
      const e = unit(sub(pts[k + 2], b)), c = add(add(b, d, -r1), e, r1), m = o.arcs ?? 5;
      for (let i = 1; i <= m; i++) { const a = Math.PI / 2 * i / m; push(add(add(c, e, -r1 * Math.cos(a)), d, r1 * Math.sin(a)), unit(add(add([0, 0, 0], d, Math.cos(a)), e, Math.sin(a)))); }
    }
  }
  return { p, t, s, length: sum, flat };
}
