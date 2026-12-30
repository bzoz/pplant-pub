// Szczegoly, ktore widac tylko z bliska, w spacerze: podwieszenia i podpory rur, wlazy, korytka z kablami, kanal wentylacyjny, lampy pod pomostami, gasnice.
// Wszystko jest z prostych bryl o niewielu scianach, bo telefon tez ma to udzwignac.
import { paint, ring, TAU } from './solid.js';
import { C, bolts } from './parts.js';
import { tier } from './tier.js';
import { BELKA, GR, clamp } from './pomosty.js';
import { znak } from './otuliny.js';
import { isBlock } from './rbmk.js';

const OBEJMA = paint(0x8f9aa3, { rough: 0.45, metal: 0.5 }), KORYTO = paint(0x9aa5ad, { rough: 0.5, metal: 0.4 }), KANAL = paint(0xb4bfc6, { rough: 0.45, metal: 0.35 }), OPRAWA = paint(0x39444e, { rough: 0.5, metal: 0.3 }), SWIECI = paint(0xffe2ac, { rough: 0.5, glow: 0.6 }), GASNICA = paint(0xc52a1c, { rough: 0.35 }), SKRZYNKA = paint(0x7f8d98, { rough: 0.5, metal: 0.25 });
const KABLE = [paint(0x20262c, { rough: 0.7 }), paint(0xd0692a, { rough: 0.7 }), paint(0x2f5f8f, { rough: 0.7 })];

/** Obejma wokol poziomej rury i to, na czym rura wisi albo stoi: pret do stropu lub koziolek do posadzki, zaleznie od tego, co blizej. */
function podpory(b, c, pietra) {
  const { s } = b, con = c.hala && c.M.find('containment'); for (const p of c.M.pipes) { const r = p.w / 2 + 6.2; p.pts.forEach((a, j) => {
    const q = p.pts[j + 1]; if (!q || Math.abs(a[1] - q[1]) > 1 || Math.abs(a[0] - q[0]) < 46) return; const y = a[1], x0 = Math.min(a[0], q[0]) + 16, x1 = Math.max(a[0], q[0]) - 16, n = Math.max(1, Math.round((x1 - x0) / 120)); for (let k = 0; k < n; k++) {
      const x = x0 + (x1 - x0) * (k + 0.5) / n, l = pietra(x); if (!l || c.M.items.some(i => i.kind !== 'containment' && i.kind !== 'crane' && x > i.x0 - 9 && x < i.x1 + 9 && y > i.y0 - 14 && y < i.y1 + 14)) continue; const nad = l.filter(v => v > y + r).sort((a, b) => a - b)[0], pod = l.filter(v => v < y - r).sort((a, b) => b - a)[0], gora = nad ? nad - y : 1e9, dol = pod !== undefined ? y - pod : 1e9;
      if (Math.min(gora, dol) > 190 || c.M.pipes.some(o => o !== p && o.pts.some((u, v) => o.pts[v + 1] && Math.abs(u[0] - o.pts[v + 1][0]) < 1 && Math.abs(u[0] - x) < 18)) || dol < gora && c.M.items.some(i => i.kind !== 'containment' && x > i.x0 - 6 && x < i.x1 + 6 && i.y1 < y && i.y1 > pod + 3)) continue;
      s.with({ keep: true }, () => { s.cyl([x - 2.4, y, 0], [x + 2.4, y, 0], r, OBEJMA, { n: 12 }); if (gora < dol) znak(b, con && nad === con.y1 - 16 ? [-3, 0, 0, 0] : [0, 0, 0, 0], () => { for (const z of [-r + 1, r - 1]) { s.bar([x, y, z], [x, nad, z], 1.8, BELKA); s.box([x - 4, nad - 1.5, z - 4], [x + 4, nad, z + 4], OPRAWA); } }); else { for (const z of [-r - 1, r + 1]) s.box([x - 2.5, pod, z - 2.5], [x + 2.5, y, z + 2.5], BELKA); s.box([x - 3, y - r - 4, -r - 3], [x + 3, y - r, r + 3], BELKA); s.box([x - 7, pod, -r - 6], [x + 7, pod + 1.6, r + 6], C.dark); } });
    } }); }
}
/** Wlaz do zbiornika: okragla pokrywa na srubach, od strony pomostu. */
function wlazy(b, c) {
  const { s } = b; for (const i of c.M.items) { if (!['boiler', 'pressurizer', 'injection'].includes(i.kind)) continue; const x = i.cx - 0.3 * i.hw, z = Math.sqrt(i.hw ** 2 - (0.3 * i.hw) ** 2) - 3, r = clamp(0.17 * i.hw, 6, 10), y = i.y0 + 0.36 * (i.y1 - i.y0); s.cyl([x, y, z - 4], [x, y, z + 3], r, C.vessel, { n: 14 }); s.cyl([x, y, z + 3], [x, y, z + 5.5], r + 2.4, OBEJMA, { n: 14 }); if (!tier.light) bolts(s, [x, y, z], 'z', r + 0.6, 5.5, 8, C.shaft, 0.9, 1.4); s.bar([x - 3, y, z + 7], [x + 3, y, z + 7], 1.1, C.dark); }
}
/** Korytko z kablami wzdluz lamanej [[x, z], ...] na wysokosci `y`, na wspornikach od sciany; `n(k)` to kierunek od sciany. */
function koryto(b, y, pts, od) {
  const { s } = b; for (let k = 0; k + 1 < pts.length; k++) { const [p, q] = [pts[k], pts[k + 1]], a = [p[0], y, p[1]], e = [q[0], y, q[1]]; s.bar(a, e, 1, KORYTO, 12); const [nx, nz] = od(p); KABLE.forEach((f, j) => { const d = (j - 1) * 3.4; s.bar([p[0] + nx * d, y + 1.6, p[1] + nz * d], [q[0] + nx * d, y + 1.6, q[1] + nz * d], 2, f); }); s.bar([p[0] - nx * 9, y - 2, p[1] - nz * 9], [p[0] + nx * 6, y - 2, p[1] + nz * 6], 2, BELKA); }
}
/** Lampa pod sufitem: oprawa i swiecaca listwa. */
const lampa = (s, x, y, z, wzdluz = true, L = 15) => { const [a, e] = wzdluz ? [L, 3] : [3, L]; s.box([x - a, y - 2.2, z - e], [x + a, y, z + e], OPRAWA); s.with({ keep: true }, () => s.box([x - a + 1, y - 3.4, z - e + 0.7], [x + a - 1, y - 2.2, z + e - 0.7], SWIECI)); };
function gasnica(s, x, y, z) { s.cyl([x, y + 6, z], [x, y + 16, z], 2.2, GASNICA, { n: 8 }); s.cyl([x, y + 16, z], [x, y + 18.5, z], 0.9, C.dark, { n: 6 }); }

export function szczegoly(b, c) {
  const { s } = b, { M } = c, con = c.hala && M.find('containment'), hale = c.houses.filter(h => !h.low), T = c.T;
  const pietra = x => { if (con && x > con.x0 + 20 && x < con.x1 - 20) return [con.y0 + 14, con.y1 - 16]; const h = hale.find(h => x > h.x0 + T && x < h.x1 - T); return h && [0, ...(h.kind === 'hall' ? h.levels.map(l => l.y) : []), h.top - 12]; };
  podpory(b, c, pietra); wlazy(b, c);
  if (con) {
    // Dookola tylnej sciany obudowy: dwa korytka i kanal wentylacyjny z kratkami.
    const Rw = con.hw - 16, luk = (r, n) => Array.from({ length: n + 1 }, (_, k) => { const a = Math.PI * (1.04 + 0.92 * k / n); return [con.cx + r * Math.cos(a), r * Math.sin(a)]; }), doSrodka = p => { const L = Math.hypot(p[0] - con.cx, p[1]); return [(con.cx - p[0]) / L, -p[1] / L]; }, H = con.y1 - con.y0;
    for (const y of [con.y0 + 0.24 * H, con.y0 + 0.52 * H]) koryto(b, y, luk(Rw - 9, 14), doSrodka); const y = con.y0 + 0.84 * H, l = luk(Rw - 15, 14); for (let k = 0; k + 1 < l.length; k++) { s.bar([l[k][0], y, l[k][1]], [l[k + 1][0], y, l[k + 1][1]], 20, KANAL, 20); if (k % 3 === 1) { const m = [(l[k][0] + l[k + 1][0]) / 2, (l[k][1] + l[k + 1][1]) / 2], n = doSrodka(m); s.bar([m[0] + n[0] * 10, y, m[1] + n[1] * 10], [m[0] + n[0] * 13, y, m[1] + n[1] * 13], 13, OPRAWA, 13); } if (k % 2) s.bar([l[k][0], y + 8, l[k][1]], [l[k][0], con.y1 - 18, l[k][1]], 2.4, BELKA); }
  }
  const blok = !con && c.hala && M.items.find(isBlock);
  if (blok) {
    // Hala RBMK: korytka i kanal wentylacyjny wzdluz tylnej sciany, a w pokojach obok reaktora korytka pod sufitem.
    const h = c.houses.find(q => q.kind === 'reactor'), D = h.D - T, B = blok.inner, e = B.side, od = u => (e > 0 ? blok.x1 : blok.x0) + e * u, W = B.wall, dal = B.annex[0].x1 - B.annex[0].x0, tyl = () => [0, 1], z0 = -D + 13, a = h.x0 + T + 6, q = h.x1 - T - 6, y = blok.y1 + 0.56 * (h.top - blok.y1);
    for (const v of [blok.y0 + 0.4 * (blok.y1 - blok.y0), blok.y1 - 40]) koryto(b, v, e > 0 ? [[a, z0], [blok.x0 - 4, z0]] : [[blok.x1 + 4, z0], [q, z0]], tyl); koryto(b, blok.y1 + 60, [[a, z0], [q, z0]], tyl);
    s.bar([a, y, z0 + 5], [q, y, z0 + 5], 20, KANAL, 20); for (let x = a + 50; x < q - 30; x += 130) s.box([x - 13, y - 6, z0 + 14.6], [x + 13, y + 6, z0 + 16.4], C.dark);
    for (const [v, w] of [[B.pool.y1 + 150, -D + W + 9], [B.annex[0].y1 - 26, -D + W + 9]]) koryto(b, v, [[Math.min(od(4), od(dal - W - 4)), w], [Math.max(od(4), od(dal - W - 4)), w]], tyl);
  }
  // Lampy pod pomostami, mniej wiecej co piec metrow, tylko tam, gdzie pod spodem jest po czym chodzic.
  const plaskie = b.podlogi.filter(p => !p.dy && !p.gdy && p.x1 - p.x0 > 60 && p.z1 - p.z0 > 40), jest = (p, x, z) => x > p.x0 && x < p.x1 && z > p.z0 && z < p.z1 && (!p.kolo || Math.hypot(x - p.kolo.x, z) < p.kolo.r - 12) && (!p.poza || Math.hypot(x - p.poza.x, z) > p.poza.r + 12);
  for (const p of plaskie) { if (p.y < 20) continue; const z = Math.min(p.z0 + 0.45 * (p.z1 - p.z0), p.z0 + 58), n = Math.max(1, Math.round((p.x1 - p.x0) / (tier.light ? 190 : 120))); for (let k = 0; k < n; k++) for (const zz of p.z0 < -60 ? [-90, 110] : [z]) { const x = p.x0 + (p.x1 - p.x0) * (k + 0.5) / n; if (jest(p, x, zz) && plaskie.some(q => q.y < p.y - 60 && jest(q, x, zz))) lampa(s, x, p.y - GR - 9, zz); } }
  // Gasnica i skrzynka z bezpiecznikami przy kazdym przejsciu.
  for (const d of b.dziury) if (d.x1 - d.x0 < 90 && d.y0 > 20) { const srodek = con && Math.abs((d.x0 + d.x1) / 2 - con.cx) < con.hw + 30, x = srodek ? null : d.x1 + 4; if (x !== null) { gasnica(s, x, d.y0, d.z1 + 9); s.box([d.x1, d.y0 + 20, d.z1 + 16], [d.x1 + 5, d.y0 + 40, d.z1 + 30], SKRZYNKA); } }
}
