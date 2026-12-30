// Ksztalty sterowni: siatka sklejana z latek. Kazda latka ma wlasny prostokat na mapie swiatla, wiec to samo rozlozenie
// wychodzi w przegladarce i przy liczeniu swiatla w Blenderze (tools/sterownia). Wymiary w metrach.

export const TAU = Math.PI * 2, RAD = Math.PI / 180;
/** Warstwy pliku `faktury.webp`; druga liczba to bok wzoru w metrach. */
export const LAYER = { paint: [0, 0.6], granite: [1, 1.5], terrazzo: [2, 1.6], wood: [3, 1.1], ceiling: [4, 0.6], hide: [5, 0.16], carpet: [6, 1.0], steel: [7, 0.3], lino: [8, 0.305], raised: [9, 0.6] };
/** Czym cos swieci: glowne swiatlo, awaryjne, zawsze. */
export const GLOW = { none: 0, main: 1, spare: 2, always: 3 };
/** Rola wierzcholka w przyrzadzie: patrz `FLEET` w farba.js. */
export const ROLE = { still: 0, turn: 1, slide: 2, lens: 3, press: 4, dial: 5, pressLens: 6 };

export const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]], sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], mul = (a, k) => [a[0] * k, a[1] * k, a[2] * k];
export const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const norm = a => { const l = Math.hypot(...a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
const lerp = (a, b, t) => a + (b - a) * t;

/** Farba: barwa sRGB, warstwa faktury, szorstkosc, metal, wypuklosc faktury i swiecenie. */
export const paint = (hex, o = {}) => ({ c: [hex >> 16 & 255, hex >> 8 & 255, hex & 255], layer: LAYER[o.layer ?? 'paint'], rough: o.rough ?? 0.45, metal: o.metal ?? 0, bump: o.bump ?? 0.3, glow: o.glow ?? 0, role: o.role ?? 0, span: o.span });

/** Uklad wspolrzednych: poczatek i trzy prostopadle osie. */
export class Place {
  constructor(o = [0, 0, 0], x = [1, 0, 0], y = [0, 1, 0], z = [0, 0, 1]) { this.o = o; this.x = x; this.y = y; this.z = z; }
  at(a = 0, b = 0, c = 0) { return [0, 1, 2].map(k => this.o[k] + this.x[k] * a + this.y[k] * b + this.z[k] * c); }
  dir(a, b, c) { return [0, 1, 2].map(k => this.x[k] * a + this.y[k] * b + this.z[k] * c); }
  move(a, b, c = 0) { return new Place(this.at(a, b, c), this.x, this.y, this.z); }
  /** Obrot wokol wlasnej osi, w radianach. */
  turn(axis, t) {
    const c = Math.cos(t), s = Math.sin(t), { x, y, z } = this, mix = (a, b, p, q) => [0, 1, 2].map(k => a[k] * p + b[k] * q);
    return axis === 'x' ? new Place(this.o, x, mix(y, z, c, s), mix(z, y, c, -s)) : axis === 'y' ? new Place(this.o, mix(x, z, c, -s), y, mix(z, x, c, s)) : new Place(this.o, mix(x, y, c, s), mix(y, x, c, -s), z);
  }
  /** Punkt swiata w tym ukladzie. */
  into(p) { const d = sub(p, this.o); return [dot(d, this.x), dot(d, this.y), dot(d, this.z)]; }
  quat() {
    const [a, b, c] = [this.x, this.y, this.z], t = a[0] + b[1] + c[2]; let q;
    if (t > 0) { const s = Math.sqrt(t + 1) * 2; q = [(b[2] - c[1]) / s, (c[0] - a[2]) / s, (a[1] - b[0]) / s, s / 4]; }
    else if (a[0] > b[1] && a[0] > c[2]) { const s = Math.sqrt(1 + a[0] - b[1] - c[2]) * 2; q = [s / 4, (b[0] + a[1]) / s, (c[0] + a[2]) / s, (b[2] - c[1]) / s]; }
    else if (b[1] > c[2]) { const s = Math.sqrt(1 + b[1] - a[0] - c[2]) * 2; q = [(b[0] + a[1]) / s, s / 4, (c[1] + b[2]) / s, (c[0] - a[2]) / s]; }
    else { const s = Math.sqrt(1 + c[2] - a[0] - b[1]) * 2; q = [(c[0] + a[2]) / s, (c[1] + b[2]) / s, s / 4, (a[1] - b[0]) / s]; }
    return q;
  }
}

/** Plaska plyta, na ktorej leza przyrzady i napisy: `place` ma poczatek w lewym dolnym rogu, z wychodzi na zewnatrz. */
export class Face {
  constructor(place, w, h, chart) { this.place = place; this.w = w; this.h = h; this.chart = chart; }
  /** Ta sama plyta, ale swiatlo bierze z innej, np. z wieka pudelka, ktore na niej stoi; `lift` podnosi jej plaszczyzne. */
  over(top, lift = 0) { const f = new Face(this.place.move(0, 0, lift), this.w, this.h), at = this.place; f.light = (x, y) => { const p = top.place.into(at.at(x, y)); return top.light(p[0], p[1]); }; return f; }
  /** Miejsce punktu plyty na mapie swiatla; dziala dopiero po `Mold.finish`. */
  light(x, y) { const c = this.chart; return c ? c.uv(Math.min(this.w, Math.max(0, x)), Math.min(this.h, Math.max(0, y))) : [0, 0]; }
}

class Chart {
  constructor(w, h, k) { this.w = w; this.h = h; this.k = k; }
  uv(a, b) { const { x, y, sx, sy, size } = this; return [(x + 0.5 + a * sx) / size, (y + 0.5 + b * sy) / size]; }
  /** To samo do liczenia swiatla: latka siega do brzegow swoich punktow, wiec nawet najmniejsza nie zostaje pusta. */
  full(a, b) { const { x, y, sx, sy, size, w, h } = this; return [(x + a * (sx + 1 / Math.max(w, 1e-6))) / size, (y + b * (sy + 1 / Math.max(h, 1e-6))) / size]; }
}

/** Lamana z zaokraglonymi rogami o promieniu `r`. */
export function bend(pts, r, n = 5) {
  const out = [pts[0]]; for (let j = 1; j < pts.length - 1; j++) { const p = pts[j], a = sub(pts[j - 1], p), b = sub(pts[j + 1], p), la = Math.hypot(...a), lb = Math.hypot(...b), k = Math.min(r, la * 0.49, lb * 0.49), A = add(p, mul(a, k / la)), B = add(p, mul(b, k / lb)); for (let i = 0; i <= n; i++) { const t = i / n; out.push([0, 1, 2].map(m => (1 - t) ** 2 * A[m] + 2 * t * (1 - t) * p[m] + t * t * B[m])); } } out.push(pts.at(-1)); return out;
}

export class Mold {
  constructor() { this.p = []; this.n = []; this.uv = []; this.c = []; this.m = []; this.l = []; this.of = []; this.i = []; this.charts = []; }
  get count() { return this.p.length / 3; }
  vert(p, n, uv, f, chart, l) {
    this.p.push(...p); this.n.push(...n); const s = f.span ?? f.layer[1]; this.uv.push(uv[0] / s, uv[1] / s);
    this.c.push(f.c[0], f.c[1], f.c[2], Math.round(f.rough * 255)); this.m.push(f.layer[0], Math.round(f.metal * 255), Math.round(Math.min(1, f.bump) * 255), f.glow || f.role ? f.glow * 16 + f.role : 0); this.of.push(chart); this.l.push(...(l ?? [0, 0]));
    return this.count - 1;
  }
  chart(w, h, k = 1) { return this.charts.push(new Chart(w, h, k)) - 1; }
  /** Latka z siatki punktow: `f(s, t)` oddaje polozenie i kierunek na zewnatrz, a `w` i `h` to jej wymiary w metrach. */
  patch(nu, nv, f, coat, w, h, { k = 1, flip = false, shift } = {}) {
    const c = this.chart(w, h, k), a = this.count, [ox, oy] = shift ?? (coat.layer[0] ? [0, 0] : [(c * 0.377) % 1, (c * 0.713) % 1]);
    for (let j = 0; j <= nv; j++) for (let i = 0; i <= nu; i++) { const s = i / nu, t = j / nv, [p, n] = f(s, t); this.vert(p, n, [s * w + ox, t * h + oy], coat, c, [s * w, t * h]); }
    for (let j = 0; j < nv; j++) for (let i = 0; i < nu; i++) { const q = a + j * (nu + 1) + i, r = q + nu + 1; if (flip) this.i.push(q, r, q + 1, q + 1, r, r + 1); else this.i.push(q, q + 1, r, q + 1, r + 1, r); }
    return c;
  }
  /** Prostokat w plaszczyznie xy ukladu, zwrocony ku z. */
  quad(place, x0, y0, x1, y1, coat, o) {
    const w = x1 - x0, h = y1 - y0, c = this.patch(1, 1, (s, t) => [place.at(x0 + s * w, y0 + t * h), place.z], coat, w, h, o); return new Face(place.move(x0, y0), w, h, this.charts[c]);
  }
  /** Dowolny czworokat z rogow a b c d (przeciwnie do zegara); `Face` lezy w jego dolnej krawedzi. */
  plate(a, b, c, d, coat, o) {
    const x = norm(sub(b, a)), z = norm(cross(x, sub(d, a))), y = cross(z, x), w = Math.max(Math.hypot(...sub(b, a)), Math.hypot(...sub(c, d))), h = dot(sub(d, a), y), low = dot(sub(d, a), x), top = Math.max(w, dot(sub(c, a), x)) - Math.min(0, low);
    const place = new Place(a, x, y, z), k = this.chart(top, h, o?.k ?? 1), chart = this.charts[k], n = this.count, [ox, oy] = o?.shift ?? (coat.layer[0] ? [0, 0] : [(k * 0.377) % 1, (k * 0.713) % 1]), lo = Math.min(0, low);
    for (const p of [a, b, c, d]) { const q = place.into(p); this.vert(p, z, [q[0] + ox, q[1] + oy], coat, k, [q[0] - lo, q[1]]); }
    this.i.push(n, n + 1, n + 2, n, n + 2, n + 3); const f = new Face(place, dot(sub(b, a), x), h, null); f.light = (u, v) => chart.uv(Math.min(top, Math.max(0, u - lo)), Math.min(h, Math.max(0, v))); f.chart = chart; return f;
  }
  /** Pudlo o srodku podstawy w poczatku ukladu, z zaokraglonymi krawedziami `r`. `skip` pomija scianki: litery x X y Y z Z. */
  box(place, w, h, d, coat, { r = 0, skip = '', k = 1, centre = false, front } = {}) {
    const a = [w / 2, h / 2, d / 2], o = centre ? place : place.move(0, h / 2, 0), P = (x, y, z) => o.at(x, y, z), faces = {};
    r = Math.min(r, a[0] * 0.98, a[1] * 0.98, a[2] * 0.98);
    const sides = [['z', 1, 0, 1], ['z', -1, 0, 1], ['x', 1, 2, 1], ['x', -1, 2, 1], ['y', 1, 0, 2], ['y', -1, 0, 2]], axis = { x: 0, y: 1, z: 2 };
    for (const [name, s, u, v] of sides) {
      if (skip.includes(s > 0 ? name.toUpperCase() : name)) continue; const m = axis[name], q = [0, 0, 0], n = [0, 0, 0]; n[m] = s;
      // Osie latki: w prawo i do gory, patrzac z zewnatrz.
      const su = name === 'z' ? s : name === 'x' ? -s : 1, sv = name === 'y' ? -s : 1, W = 2 * (a[u] - r), H = 2 * (a[v] - r), paint = name === 'z' && s > 0 && front ? front : coat;
      const at = (i, j) => { q[m] = s * a[m]; q[u] = su * (i - 0.5) * W; q[v] = sv * (j - 0.5) * H; return P(...q); }, N = o.dir(...n); const c = this.patch(1, 1, (i, j) => [at(i, j), N], paint, W, H, { k });
      const X = [0, 0, 0], Y = [0, 0, 0]; X[u] = su; Y[v] = sv; faces[s > 0 ? name.toUpperCase() : name] = new Face(new Place(at(0, 0), o.dir(...X), o.dir(...Y), N), W, H, this.charts[c]);
    }
    if (r > 0) this._edges(o, a, r, coat, k, skip);
    return faces;
  }
  /** Scieta krawedz miedzy sciankami; gladkie normalne robia z niej zaokraglenie, a naroznik bierze swiatlo z konca krawedzi. */
  _edges(o, a, r, coat, k, skip) {
    const rim = {};
    for (const [m, u, v] of [[0, 1, 2], [1, 2, 0], [2, 0, 1]]) for (const su of [-1, 1]) for (const sv of [-1, 1]) {
      const L = 2 * (a[m] - r), side = 'xyz', gone = s => skip.includes(s > 0 ? side[u].toUpperCase() : side[u]) || false; if (gone(su) || skip.includes(sv > 0 ? side[v].toUpperCase() : side[v])) continue;
      const f = (s, t) => { const p = [0, 0, 0], n = [0, 0, 0]; p[m] = (s - 0.5) * L; p[u] = su * (a[u] - r * t); p[v] = sv * (a[v] - r * (1 - t)); n[u] = su * (1 - t); n[v] = sv * t; return [o.at(...p), norm(o.dir(...n))]; };
      const c = this.patch(1, 1, f, coat, L, r * 1.42, { k, flip: su * sv > 0 }); if (m === 0) rim[`${su}${sv}`] = [c, L];
    }
    for (const x of [-1, 1]) for (const y of [-1, 1]) for (const z of [-1, 1]) {
      if (skip.includes(x > 0 ? 'X' : 'x') || skip.includes(y > 0 ? 'Y' : 'y') || skip.includes(z > 0 ? 'Z' : 'z')) continue;
      const [c, L] = rim[`${y}${z}`], n = this.count, s = [x, y, z]; for (let m = 0; m < 3; m++) { const p = s.map((v, j) => v * (a[j] - (j === m ? 0 : r))), q = [0, 0, 0]; q[m] = s[m]; this.vert(o.at(...p), o.dir(...q), [0, 0], coat, c, [x > 0 ? L : 0, r * 0.71]); }
      if (x * y * z > 0) this.i.push(n, n + 1, n + 2); else this.i.push(n, n + 2, n + 1);
    }
  }
  /** Bryla obrotowa wokol osi y ukladu: profil to punkty [promien, wysokosc] od dolu; ostry kat profilu lamie normalna. */
  lathe(place, profile, n, coat, { k = 1, from = 0, sweep = TAU, crease = 0.6 } = {}) {
    let run = [profile[0]]; const runs = [], dirOf = (a, b) => { const d = [b[0] - a[0], b[1] - a[1]], l = Math.hypot(...d) || 1; return [d[1] / l, -d[0] / l]; };
    for (let j = 1; j < profile.length; j++) { run.push(profile[j]); const q = profile[j + 1]; if (!q) break; const a = dirOf(profile[j - 1], profile[j]), b = dirOf(profile[j], q); if (a[0] * b[0] + a[1] * b[1] < crease) { runs.push(run); run = [profile[j]]; } } runs.push(run);
    for (const q of runs) {
      const nrm = q.map((_, j) => { const a = j ? dirOf(q[j - 1], q[j]) : null, b = j < q.length - 1 ? dirOf(q[j], q[j + 1]) : null, d = [(a?.[0] ?? 0) + (b?.[0] ?? 0), (a?.[1] ?? 0) + (b?.[1] ?? 0)], l = Math.hypot(...d) || 1; return [d[0] / l, d[1] / l]; });
      const len = q.reduce((s, p, j) => s + (j ? Math.hypot(p[0] - q[j - 1][0], p[1] - q[j - 1][1]) : 0), 0), wide = Math.max(...q.map(p => p[0]), 1e-4) * Math.abs(sweep);
      this.patch(n, q.length - 1, (s, t) => { const j = Math.round(t * (q.length - 1)), g = from + s * sweep, c = Math.cos(g), d = -Math.sin(g), [r, y] = q[j], [nr, ny] = nrm[j]; return [place.at(r * c, y, r * d), norm(place.dir(nr * c, ny, nr * d))]; }, coat, wide, Math.max(len, 1e-3), { k });
    }
  }
  /** Rura po lamanej o promieniu `r`. */
  tube(pts, r, n, coat, { k = 1, close = false } = {}) {
    const frames = []; let up = null; for (let j = 0; j < pts.length; j++) { const t = norm(sub(pts[Math.min(pts.length - 1, j + 1)], pts[Math.max(0, j - 1)])); up ??= Math.abs(t[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0]; const x = norm(cross(up, t)), y = cross(t, x); up = y; frames.push([x, y]); }
    const len = pts.reduce((s, p, j) => s + (j ? Math.hypot(...sub(p, pts[j - 1])) : 0), 0);
    const c = this.patch(n, pts.length - 1, (s, t) => { const j = Math.round(t * (pts.length - 1)), [x, y] = frames[j], a = s * TAU, d = add(mul(x, Math.cos(a)), mul(y, Math.sin(a))); return [add(pts[j], mul(d, r)), d]; }, coat, TAU * r, len, { k });
    if (close) for (const [j, s] of [[0, -1], [pts.length - 1, 1]]) { const [x, y] = frames[j], z = mul(cross(x, y), s), m = this.count; for (let a = 0; a < n; a++) { const g = a / n * TAU; this.vert(add(pts[j], add(mul(x, r * Math.cos(g)), mul(y, r * Math.sin(g)))), z, [0, 0], coat, c, [g * r, s > 0 ? len : 0]); } for (let a = 1; a < n - 1; a++) if (s > 0) this.i.push(m, m + a, m + a + 1); else this.i.push(m, m + a + 1, m + a); }
  }
  /** Plaski wypukly wielokat o grubosci `d`: punkty przeciwnie do zegara w plaszczyznie xy, przod ku z. */
  slab(place, pts, d, coat, { k = 1, back = false, edge = coat, r = 0 } = {}) {
    const xs = pts.map(p => p[0]), ys = pts.map(p => p[1]), x0 = Math.min(...xs), y0 = Math.min(...ys), w = Math.max(...xs) - x0, h = Math.max(...ys) - y0, c = this.chart(w, h, k), n = this.count;
    for (const p of pts) this.vert(place.at(p[0], p[1], d), place.z, [p[0], p[1]], coat, c, [p[0] - x0, p[1] - y0]); for (let a = 1; a < pts.length - 1; a++) this.i.push(n, n + a, n + a + 1);
    if (back) { const m = this.count, e = this.chart(w, h, k), z = mul(place.z, -1); for (const p of pts) this.vert(place.at(p[0], p[1], 0), z, [p[0], p[1]], coat, e, [p[0] - x0, p[1] - y0]); for (let a = 1; a < pts.length - 1; a++) this.i.push(m, m + a + 1, m + a); }
    pts.forEach((p, j) => { const q = pts[(j + 1) % pts.length], l = Math.hypot(q[0] - p[0], q[1] - p[1]), N = place.dir((q[1] - p[1]) / l, -(q[0] - p[0]) / l, 0); if (l > 1e-5) this.patch(1, 1, (s, t) => [place.at(lerp(p[0], q[0], s), lerp(p[1], q[1], s), t * d), N], edge, l, d, { k, flip: false }); });
    return new Face(place.move(x0, y0, d), w, h, this.charts[c]);
  }

  /** Plaski wielokat dowolnego ksztaltu, przeciwnie do zegara, bez grubosci. */
  poly(place, pts, coat, { k = 1 } = {}) {
    const xs = pts.map(p => p[0]), ys = pts.map(p => p[1]), x0 = Math.min(...xs), y0 = Math.min(...ys), c = this.chart(Math.max(...xs) - x0, Math.max(...ys) - y0, k), n = this.count; for (const p of pts) this.vert(place.at(p[0], p[1]), place.z, p, coat, c, [p[0] - x0, p[1] - y0]);
    const left = pts.map((_, j) => j), turn = (a, b, d) => (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0]); let guard = 999;
    while (left.length > 2 && guard--) for (let j = 0; j < left.length; j++) { const [a, b, d] = [left.at(j - 1), left[j], left[(j + 1) % left.length]], [A, B, D] = [pts[a], pts[b], pts[d]]; if (turn(A, B, D) <= 1e-12 && left.length > 3) continue; if (left.some(q => q !== a && q !== b && q !== d && turn(A, B, pts[q]) > -1e-12 && turn(B, D, pts[q]) > -1e-12 && turn(D, A, pts[q]) > -1e-12)) continue; this.i.push(n + a, n + b, n + d); left.splice(j, 1); break; }
  }
  /** Uklada latki na kwadratowej mapie swiatla: najgesciej, jak sie zmieszcza, i zawsze tak samo. */
  pack(size) {
    const L = this.charts, order = L.map((c, i) => i).sort((a, b) => L[b].h * L[b].k - L[a].h * L[a].k || a - b), pad = 2;
    const fit = d => {
      let x = 0, y = 0, row = 0; const put = [];
      for (const i of order) {
        const c = L[i], w = Math.max(2, Math.round(c.w * c.k * d)), h = Math.max(2, Math.round(c.h * c.k * d)); if (w + pad > size) return null;
        if (x + w + pad > size) { x = 0; y += row; row = 0; } if (y + h + pad > size) return null; put.push([i, x + 1, y + 1, w, h]); x += w + pad; row = Math.max(row, h + pad);
      } return put;
    };
    let d = 400, best; while (!(best = fit(d))) { d *= 0.97; if (d < 2) throw new Error('mapa swiatla jest za mala'); }
    for (const [i, x, y, w, h] of best) Object.assign(L[i], { x, y, sx: (w - 1) / Math.max(L[i].w, 1e-6), sy: (h - 1) / Math.max(L[i].h, 1e-6), size }); this.density = d; return d;
  }
  /** Wspolrzedne na mapie swiatla dla kazdego wierzcholka. */
  lights(full = false) { const o = new Float32Array(this.count * 2); for (let v = 0; v < this.count; v++) { const c = this.charts[this.of[v]], q = full ? c.full(this.l[2 * v], this.l[2 * v + 1]) : c.uv(this.l[2 * v], this.l[2 * v + 1]); o[2 * v] = q[0]; o[2 * v + 1] = q[1]; } return o; }
  /** Skrot ksztaltu: mapa swiatla pasuje tylko do tej samej sterowni. */
  print() { let h = 2166136261; const eat = v => { h = Math.imul(h ^ (Math.round(v * 2000) | 0), 16777619); }; for (const c of this.charts) { eat(c.w); eat(c.h); eat(c.k); } for (let k = 0; k < this.p.length; k += 7) eat(this.p[k]); return (h >>> 0).toString(16); }
  /** Polozenia sa zaokraglone, zeby sasiednie latki mialy co do bitu ten sam brzeg: inaczej w szparach blyszcza pojedyncze punkty. */
  geometry(THREE, lit = true) {
    const g = new THREE.BufferGeometry(), n = new Int8Array(this.count * 4); for (let v = 0; v < this.count; v++) for (let k = 0; k < 3; k++) n[4 * v + k] = Math.round(this.n[3 * v + k] * 127);
    g.setAttribute('position', new THREE.BufferAttribute(Float32Array.from(this.p, v => Math.round(v * 32768) / 32768), 3)); g.setAttribute('normal', new THREE.BufferAttribute(n, 4, true));
    g.setAttribute('uv', new THREE.BufferAttribute(new Float32Array(this.uv), 2)); g.setAttribute('aCoat', new THREE.BufferAttribute(new Uint8Array(this.c), 4, true)); g.setAttribute('aKind', new THREE.BufferAttribute(new Uint8Array(this.m), 4));
    if (lit) g.setAttribute('aLight', new THREE.BufferAttribute(this.lights(), 2)); g.setIndex(new THREE.BufferAttribute(this.count > 65535 ? new Uint32Array(this.i) : new Uint16Array(this.i), 1)); return g;
  }
}
