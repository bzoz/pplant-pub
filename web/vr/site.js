// Teren zakladu. Na prawdziwym stole (AR) makieta ma swoja podstawe: rame, trawe, droge i drzewka (`c.stage`). W swiecie po horyzont
// zamiast niej jest zaklad w prawdziwej skali: plot, parking, biurowiec, latarnie (`c.around`), a reszte dodaje `world.js`.
import * as THREE from 'three';
import { Solid, GROUP as G, TEX, TAU, paint, w, half, ring, path, vec } from './solid.js';
import { C, person, rail, stand, ladder } from './parts.js';

const L = {
  grass: paint(0x66793f, { rough: 0.95, tex: TEX.grass }), lawn: paint(0x728549, { rough: 0.95, tex: TEX.grass }),
  road: paint(0x55585c, { rough: 0.9, tex: TEX.asphalt }), walk: paint(0xa9a49a, { rough: 0.9, tex: TEX.floor }), gravel: paint(0x9b9488, { rough: 0.95, tex: TEX.asphalt }),
  soil: paint(0x7b5638, { rough: 0.95, tex: TEX.soil }), wood: paint(0x5a3820, { rough: 0.38, tex: TEX.wood }), brass: paint(0xc79a4b, { rough: 0.3, metal: 0.95 }), line: paint(0xe9e6da, { rough: 0.8 }),
  trunk: paint(0x5a4130, { rough: 0.95 }), slate: paint(0x3b4047, { rough: 0.5, tex: TEX.floor }),
};
const GREENS = [0x4d6b35, 0x5b7a3b, 0x42613a, 0x6c8440, 0x7a8a3f].map(k => paint(k, { rough: 0.95, tex: TEX.grass, scale: 1.4 }));

/** Bryly, ktore nie ida za cieciem; los maja tylko ci, ktorzy uciekaja przed wybuchem. */
class Plain extends Solid { with(o, f) { if (o?.wreck) super.with(o, f); else f(); } }

export function random(seed) { let a = seed >>> 0; return () => { a = a + 0x6d2b79f5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; }

function tree(s, x, y, z, h, r, kind) {
  const f = GREENS[Math.floor(r() * GREENS.length)];
  s.cyl([x, y, z], [x, y + h * 0.4, z], h * 0.035, L.trunk, { n: 5, open: true });
  if (kind) for (let k = 0; k < 4; k++) s.cyl([x, y + h * (0.14 + 0.2 * k), z], [x, y + h * (0.46 + 0.185 * k), z], h * (0.25 - 0.05 * k), f, { n: 8, r1: 0, open: true });
  else { s.ball([x, y + h * 0.62, z], h * 0.27, f, { n: 8, m: 5, k: [1, 1.15, 1] }); for (let k = 0; k < 3; k++) { const a = TAU * (k / 3 + r()); s.ball([x + Math.cos(a) * h * 0.17, y + h * (0.48 + 0.12 * r()), z + Math.sin(a) * h * 0.17], h * 0.19, f, { n: 7, m: 4 }); } }
}
function car(s, x, z, turn, color, k = 1) {
  const f = paint(color, { rough: 0.25, metal: 0.3 }), u = Math.cos(turn), v = Math.sin(turn);
  // Auto sklada sie z prostopadloscianow rownoleglych do osi, wiec skreca tylko o cwierc obrotu.
  const at = (a, b, c) => [x + (a * u - c * v) * k, 1 + b * k, z + (a * v + c * u) * k];
  s.box(at(-22, 4, -9), at(22, 11, 9), f, { bevel: 2 }); s.box(at(-12, 11, -8), at(11, 18, 8), C.glass, { bevel: 2.5 }); s.box(at(-10, 17.6, -7.4), at(9, 18.8, 7.4), f);
  for (const a of [-13, 13]) for (const c of [-1, 1]) s.cyl(at(a, 4, c * 6.5), at(a, 4, c * 9.4), 4.2 * k, C.black, { n: 12 });
  for (const c of [-6, 6]) { s.box(at(21.6, 7, c - 1.6), at(22.4, 9.4, c + 1.6), paint(0xfff1cf, { glow: 0.5 })); s.box(at(-22.4, 7, c - 1.6), at(-21.6, 9.4, c + 1.6), paint(0xd02a1a, { glow: 0.35 })); }
}
function truck(s, x, z, k) {
  s.box([x - 52 * k, 7, z - 11 * k], [x + 20 * k, 40 * k, z + 11 * k], C.white, { bevel: 1.5 }); s.box([x + 24 * k, 6, z - 10 * k], [x + 44 * k, 32 * k, z + 10 * k], C.orange, { bevel: 3 }); s.box([x + 38 * k, 19 * k, z - 8 * k], [x + 44.8 * k, 29 * k, z + 8 * k], C.glass);
  s.box([x - 52 * k, 4, z - 8 * k], [x + 42 * k, 8, z + 8 * k], C.black); for (const a of [-42, -30, 32]) for (const c of [-1, 1]) s.cyl([x + a * k, 6, z + c * 8 * k], [x + a * k, 6, z + c * 11.4 * k], 5.4 * k, C.black, { n: 12 });
}

/** Tasma drogi albo chodnika lezaca na trawie. */
const strip = (s, x0, x1, z0, z1, f, y = 0.9) => s.box([x0, -2, z0], [x1, y, z1], f, { step: 40 });

export function grounds(world) {
  const U = world.M.unit, c = { ...world, s: world.stage = new Plain(), H: Math.min(84, Math.max(26, 1.3 * U)) }, still = world.s, near = [];
  world.around = new Plain(); world.feet = []; world.later = [];
  const { M, s } = c, r = random(7 + M.items.length * 13 + M.pipes.length), solid = !!(M.hull || M.engine);
  const deepest = Math.max(165, ...c.houses.map(h => h.D), ...M.all('containment').map(i => solid ? 0 : i.hw + 10));
  const k = Math.max(1, Math.min(2.2, c.H / 26)), pad = solid ? 150 : 118, R = M.hull ? (M.hull.y1 - M.hull.y0) / 2 : 0, x0 = M.hull ? M.hull.x0 - R * 1.5 - 70 : M.span[0] - pad, x1 = M.hull ? M.hull.x1 + R * 1.9 + 110 : M.span[1] + pad, z1 = M.hull ? 430 : M.engine ? 300 : deepest + 150 + (k - 1) * 95, z0 = M.hull ? -430 : M.engine ? -300 : -(deepest + 215);
  const low = -30, frame = -62, e = 15;
  // Rama: pas gruntu miedzy trawa a drewnem.
  s.box([x0 - e, frame, z0 - e], [x1 + e, low, z1 + e], L.wood, { bevel: 5 });
  s.box([x0 - e - 6, frame - 8, z0 - e - 6], [x1 + e + 6, frame + 4, z1 + e + 6], L.wood, { bevel: 4 });
  s.box([x0 - 4, low, z0 - 4], [x1 + 4, low + 4, z1 + 4], L.brass);
  world.base = c.base = { x0, x1, z0, z1, bottom: frame - 8, edge: e };
  world.plaque = { x: (x0 + x1) / 2, y: (low + frame) / 2, z: z1 + e, w: Math.min(430, (x1 - x0) * 0.4), h: 24 };
  if (solid) {
    s.box([x0, low + 4, z0], [x1, 0, z1], L.slate, { step: 60 });
    world.box = new THREE.Box3(new THREE.Vector3(x0 - 25, frame - 8, z0 - 25), new THREE.Vector3(x1 + 25, Math.max(...M.items.map(i => i.y1), M.hull ? M.hull.y1 + 190 : 0) + 30, z1 + 25));
    if (M.hull) for (let k = 0; k < 5; k++) { const h = M.hull, R = (h.y1 - h.y0) / 2, y = (h.y0 + h.y1) / 2, X = h.x0 + (h.x1 - h.x0) * (k + 0.5) / 5; const z = R * 0.62; s.box([X - 26, 0, -z], [X + 26, 9, z], C.black, { bevel: 2 }); for (const e of [-1, 1]) s.box([X - 20, 9, e > 0 ? z - 44 : -z], [X + 20, y - Math.sqrt(R * R - (z - 44) ** 2) + 3, e > 0 ? z : -z + 44], C.dark, { step: 50 }); }
    return;
  }
  s.box([x0, low + 4, z0], [x1, 0, z1], L.grass, { step: 36, paints: { 0: L.soil, 1: L.soil, 4: L.soil, 5: L.soil } });
  // Skarpa: chlodnia i jej pompy stoja wyzej niz reszta.
  const hall = c.houses.find(h => h.kind === 'hall'), high = M.items.filter(i => i.kind === 'tower' || (i.kind === 'pump' && ['cold', 'hot'].includes(i.role) && !c.inside(i.cx)));
  const tower = M.find('tower');
  let hill = null;
  if (tower && high.length) {
    const top = Math.min(...high.map(i => i.y0)) - 4, a = Math.min(...high.map(i => i.x0)) - 24, b = Math.max(...high.map(i => i.x1)) + 26, right = tower.cx > 0;
    const wall = c.houses.filter(h => right ? h.x1 < tower.x0 : h.x0 > tower.x1).map(h => right ? h.x1 : h.x0);
    if (top > 12) {
      const lo = right ? Math.max(a, ...wall.map(v => v + 5)) : Math.max(a, x0 + 30), hi = right ? Math.min(b, x1 - 30) : Math.min(b, ...wall.map(v => v - 5)), D = tower.hw + 34, sl = Math.min(70, top * 0.75);
      hill = { x0: lo, x1: hi, z0: -D, z1: D, top, sl, right };
      mound(s, still, hill, x0, x1); world.ground = c.ground = x => x > lo - 2 && x < hi + 2 ? top : 0;
      c.slabs.push({ x0: lo, x1: hi, y: top });
      still.revolve(ring(0, tower.hw + 20, 0, 1.4), L.gravel, { o: [tower.cx, top - 0.4, 0], n: 64, step: 60 });
      const px = high.filter(i => i.kind === 'pump'); for (const p of px) strip2(still, p.x0 - 16, p.x1 + 16, -86, 34, top, L.walk);
      const W = right ? lo + 4 : hi - 4; rail(world, top, [[W, -D + 4], [W, D - 4]]);
      person(world, W + (right ? 22 : -22), top + 1, 56, 0.9); person(world, W + (right ? 34 : -34), top + 1, 62, -2.2, C.navy);
    }
  }
  world.hill = c.hill = hill;
  const inHill = (x, z, m = 0) => hill && x > hill.x0 - (hill.right ? 0 : hill.sl) - m && x < hill.x1 + (hill.right ? hill.sl : 0) + m && z > hill.z0 - hill.sl - m && z < hill.z1 + hill.sl + m;
  // Droga z przodu, dojazdy do bram i parking.
  const zr = z1 - 62 - (k - 1) * 45, front = Math.max(...c.houses.map(h => h.D), 100);
  strip(s, x0 + 0.5, x1 - 0.5, zr, zr + 40 * k, L.road); for (let x = x0 + 14; x < x1 - 30; x += 46) s.box([x, 0.4, zr + 19 * k], [x + 22, 1.25, zr + 21.4 * k], L.line);
  for (const z of [zr - 5, zr + 40 * k]) strip(s, x0 + 0.5, x1 - 0.5, z, z + 5, L.walk, 2);
  for (const h of c.houses) if (!h.low) { const x = h.x0 + (h.x1 - h.x0) * (h.kind === 'hall' ? 0.8 : h.kind === 'reactor' ? 0.16 : 0.5); strip(s, x - 34, x + 34, h.D, zr, L.road, 1.1); strip(s, h.x0 - 8, h.x1 + 8, -h.D - 12, h.D + 12, L.walk, 0.7); }
  // Opaska wokol obudowy znika razem z ziemia nad wykopem, inaczej wisialaby w powietrzu.
  for (const i of M.all('containment')) if (!c.boxed) still.revolve(ring(0, i.hw + 26, -1, 0.8), w(L.walk, G.slab), { o: [i.cx, 0, 0], n: 80, step: 60 });
  const cars = [0xb93a2b, 0x2f5f8f, 0xd9d5c9, 0x3d4a50, 0xd8a32a, 0x4d7a5a];
  world.later = [() => {
    const doors = (world.doors ?? []).map(d => d[0]);
    // Parking tam, gdzie z przodu jest wolna trawa.
    let px = null; for (let x = x0 + 60; x < x1 - 200 * k && px === null; x += 20) if (doors.every(d => d < x - 60 || d > x + 176 * k + 54) && !inHill(x + 80 * k, zr - 40, 20)) px = x;
    if (px !== null && zr - front > 58 * k) { strip(s, px, px + 176 * k, zr - 46 * k, zr - 4, L.road, 1); for (let n = 0; n <= 6; n++) s.box([px + (6 + n * 27) * k, 0.5, zr - 44 * k], [px + (7.4 + n * 27) * k, 1.3, zr - 14 * k], L.line); for (let n = 0; n < 6; n++) if (n !== 2 && n !== 4) car(s, px + (20 + n * 27) * k, zr - 28 * k, Math.PI / 2, cars[n % 6], 0.72 * k); }
    car(s, x0 + (x1 - x0) * 0.62, zr + 29 * k, 0, 0xb93a2b, 0.8 * k); truck(s, x0 + (x1 - x0) * 0.3, zr + 10 * k, 0.8 * k);
    for (const [q, z, t, f] of [[0.45, zr - 2, 1, C.person], [0.462, zr - 2.5, 2.8, C.navy], [0.72, zr - 3, 0.2, C.person], [0.15, zr - 3, -1, C.red]]) person(c, x0 + (x1 - x0) * q, 2, z, t, f);
    if (doors[0] !== undefined) person(c, doors[0] + 46, 1.1, front + 26, 0.5);
    // Latarnie wzdluz drogi.
    for (let x = x0 + 70; x < x1 - 40; x += 175 * k) { const h = 74 * k; s.cyl([x, 0, zr - 8], [x, h, zr - 8], 1.7 * k, C.frame, { n: 7, r1: 1.1 * k }); s.bar([x, h, zr - 9], [x, h + 2, zr + 8 * k], 1.6 * k, C.frame); s.box([x - 2.4 * k, h, zr + 4 * k], [x + 2.4 * k, h + 1.6, zr + 13 * k], paint(0xffe0a8, { glow: 0.6 })); }
    greens();
    if (!solid) plot(world, front, doors);
  }];
  // Ogrodzenie dookola.
  const fence = (a, b) => { const n = Math.max(1, Math.round(Math.hypot(b[0] - a[0], b[1] - a[1]) / 44)), at = (t, y) => [a[0] + (b[0] - a[0]) * t, y, a[1] + (b[1] - a[1]) * t]; for (let q = 0; q <= n; q++) s.bar(at(q / n, 0), at(q / n, 25), 1.5, C.frame); for (const y of [8, 16, 24]) s.bar(at(0, y), at(1, y), 0.7, C.steel); };
  const m = 9; fence([x0 + m, z0 + m], [x1 - m, z0 + m]); fence([x0 + m, z0 + m], [x0 + m, zr - 14]); fence([x1 - m, z0 + m], [x1 - m, zr - 14]);
  // Rozdzielnia za hala.
  if (hall && M.find('generator')) yard(world, s, hall, M.find('generator'), z0), c.keep = world.keep;
  if (c.boxed && !c.hala && c.houses.some(h => h.kind === 'reactor') && M.fuel !== 'pool') { // Komin wentylacyjny.
    const h = c.houses.find(q => q.kind === 'reactor'), x = h.x0 + 56, z = -h.D - 52, H = h.top + 120, st = [paint(0xd8d2c4, { rough: 0.8, tex: TEX.concrete }), paint(0xb4412f, { rough: 0.8, tex: TEX.concrete })];
    { const s = still, c = world; s.cyl([x, 0, z], [x, 26, z], 30, C.concrete, { n: 28, r1: 26 }); const n = 11, R = t => 21 - 9 * t; for (let q = 0; q < n; q++) s.cyl([x, 26 + (H - 26) * q / n, z], [x, 26 + (H - 26) * (q + 1) / n, z], R(q / n), st[q > n - 6 ? q % 2 : 0], { n: 28, r1: R((q + 1) / n) });
    c.vent = [x, H + 8, z]; s.cyl([x, H, z], [x, H + 1, z], 9, C.black, { n: 20 }); for (const q of [0.5, 0.82]) { s.revolve(ring(R(q), R(q) + 13, 0, 2.5), C.frame, { o: [x, 26 + (H - 26) * q, z], n: 24 }); } for (let q = 0; q < 3; q++) s.ball([x + 12 * Math.cos(q * 2.1), H + 3, z + 12 * Math.sin(q * 2.1)], 3, paint(0xff4030, { glow: 0.8 }), { n: 8 });
    ladder(c, x, z + 21, 26, H - 40); }
  }
  const busy = (x, z, q) => c.houses.some(h => x > h.x0 - q && x < h.x1 + q && Math.abs(z) < h.D + q) || M.all('containment').some(i => Math.hypot(x - i.cx, z) < i.hw + q + 8) || z > zr - 12 - q * 0.4 && z < zr + 46 * k || (c.keep ?? []).some(b => x > b[0] - q && x < b[1] + q && z > b[2] - q && z < b[3] + q);
  const greens = () => {
    for (let n = 0; n < 420; n++) {
      const x = x0 + 14 + r() * (x1 - x0 - 28), z = z0 + 16 + r() * (z1 - z0 - 26), edge = Math.min(x - x0, x1 - x, z - z0, 1e9);
      // Przed budynkami zostaje otwarty widok, a drzewa rosna z tylu i po bokach.
      const want = z < -front - 20 ? 0.85 : edge < 90 && z < front ? 0.7 : z > zr + 44 ? 0.12 : 0.05;
      if (r() > want || busy(x, z, 16) || inHill(x, z, 6)) continue;
      const h = ((z > 0 ? 30 : 52) + r() * (z > 0 ? 18 : 48)) * Math.min(k, 1.6); tree(s, x, -0.5, z, h, r, r() < 0.62);
      (c.keep ??= []).push([x - 9, x + 9, z - 9, z + 9]);
    }
    if (hill) for (let n = 0; n < 60; n++) { const a = r(), q = 0.25 + r() * 0.5, z = (r() < 0.5 ? -1 : 1) * (hill.z1 + hill.sl * q), x = hill.x0 + 20 + a * (hill.x1 - hill.x0 - 30); if (z > 0 && z > zr - 14) continue; tree(s, x, hill.top * (1 - q) - 1, z, z > 0 ? 16 + r() * 12 : 34 + r() * 30, r, z < 0 && r() < 0.7); }
    for (let n = 0; n < 90; n++) { const x = x0 + 14 + r() * (x1 - x0 - 28), z = -front + r() * (zr - 14 + front); if (busy(x, z, 5) || inHill(x, z, 4)) continue; s.ball([x, 2, z], 4 + r() * 4, GREENS[n % 5], { n: 7, m: 4 }); }
  };
  const tops = [...M.items.map(i => i.y1), ...c.houses.map(h => h.top + 24), !c.boxed && M.find('containment') ? M.find('containment').y1 + M.find('containment').hw * 0.5 + 10 + (M.find('containment').kit?.roof ? 110 : 0) : 0];
  world.box = new THREE.Box3(new THREE.Vector3(x0 - 25, frame - 8, z0 - 25), new THREE.Vector3(x1 + 25, Math.max(...tops, c.boxed && M.fuel !== 'pool' ? Math.max(...c.houses.map(h => h.top)) + 130 : 0) + 10, z1 + 25));
}
const strip2 = (s, x0, x1, z0, z1, y, f) => s.box([x0, y - 2, z0], [x1, y + 1.2, z1], f, { step: 40 });

/** Skarpa z trawa; od strony hali ma mur oporowy ze schodami. */
function mound(s, still, h) {
  const { x0, x1, z0, z1, top, sl, right } = h, a = right ? x0 : x0 - sl, b = right ? x1 + sl : x1, n = 26;
  s.box([x0, top - 1, z0], [x1, top, z1], L.lawn, { step: 36 });
  const side = (p, q, u, v) => { // Pochyly bok: gora p-q, dol u-v.
    const e = vec.unit(vec.cross(vec.sub(q, p), vec.sub(u, p))), f = e[1] < 0 ? e.map(t => -t) : e, m = Math.ceil(vec.len(vec.sub(q, p)) / 34), k = 4, z = s.n;
    for (let j = 0; j <= k; j++) for (let i = 0; i <= m; i++) { const A = vec.add(p, vec.sub(q, p), i / m), B = vec.add(u, vec.sub(v, u), i / m), P = vec.add(A, vec.sub(B, A), j / k); s.vertex(P, f, i / m * vec.len(vec.sub(q, p)), j / k * sl * 1.4, L.grass); }
    for (let j = 0; j < k; j++) for (let i = 0; i < m; i++) { const w = z + j * (m + 1) + i; s.quad(w, w + 1, w + m + 2, w + m + 1); }
  };
  side([x0, top, z1], [x1, top, z1], [a, 0, z1 + sl], [b, 0, z1 + sl]); side([x0, top, z0], [x1, top, z0], [a, 0, z0 - sl], [b, 0, z0 - sl]);
  if (right) side([x1, top, z0], [x1, top, z1], [b, 0, z0 - sl], [b, 0, z1 + sl]); else side([x0, top, z0], [x0, top, z1], [a, 0, z0 - sl], [a, 0, z1 + sl]);
  s = still;
  // Mur oporowy.
  const W = right ? x0 : x1, d = right ? -1 : 1, T = 7;
  s.box([W, -2, z0 - 2], [W + d * T, top + 4, z1 + 2], C.concrete, { step: 34 });
  for (const e of [-1, 1]) { const z = e > 0 ? z1 : z0, loop = [[z, 0], [z + e * sl, 0], [z, top + 4]]; wedge(s, loop, W, W + d * T, C.concrete); }
  // Schody przy murze z przodu.
  const m = Math.round(top / 7), run = Math.min(96, top * 0.9), zs = z1 * 0.35; for (let k = 0; k < m; k++) s.box([W + d * T, 0, zs + run * (1 - (k + 1) / m)], [W + d * (T + 15), top * (k + 1) / m, zs + run * (1 - k / m)], C.dark);
}
function wedge(s, loop, xa, xb, f) {
  const [p, q, r] = loop;
  for (const [x, k] of [[Math.min(xa, xb), -1], [Math.max(xa, xb), 1]]) { const id = loop.map(v => s.vertex([x, v[1], v[0]], [k, 0, 0], v[0], v[1], f)); s.face(...id); }
  for (const [u, v] of [[p, q], [q, r], [r, p]]) { const l = Math.hypot(v[0] - u[0], v[1] - u[1]); let e = [0, (v[0] - u[0]) / l, -(v[1] - u[1]) / l]; const c = [(p[0] + q[0] + r[0]) / 3, (p[1] + q[1] + r[1]) / 3], m = [(u[0] + v[0]) / 2 - c[0], (u[1] + v[1]) / 2 - c[1]]; if (e[2] * m[0] + e[1] * m[1] < 0) e = e.map(t => -t); s.quad(s.vertex([xa, u[1], u[0]], e, 0, 0, f), s.vertex([xb, u[1], u[0]], e, 7, 0, f), s.vertex([xb, v[1], v[0]], e, 7, l, f), s.vertex([xa, v[1], v[0]], e, 0, l, f)); }
}

/** Transformator za hala i slupy, ktorymi prad wychodzi z makiety. */
function yard(c, stage, hall, gen, z0) {
  let s = c.s; const x = gen.cx, z = -hall.D - 78, green = paint(0x5c7466, { rough: 0.5, metal: 0.2, tex: TEX.steel });
  s.box([x - 74, 0, z - 48], [x + 74, 3, z + 46], L.gravel); for (const e of [-78, 78]) s.box([x + e - 5, 0, z - 48], [x + e + 5, 92, z + 40], C.concrete, { step: 34 });
  s.box([x - 40, 8, z - 20], [x + 40, 62, z + 20], green, { bevel: 3 }); s.box([x - 44, 3, z - 22], [x + 44, 8, z + 22], C.black); s.box([x - 42, 60, z - 22], [x + 42, 65, z + 22], green, { bevel: 1.5 });
  for (let k = 0; k < 9; k++) for (const e of [-1, 1]) s.box([x - 34 + k * 8.4, 14, z + e * 22], [x - 31.5 + k * 8.4, 54, z + e * 36], green);
  s.cyl([x - 34, 82, z + 6], [x + 14, 82, z + 6], 9, green, { n: 18 }); for (const e of [-24, 4]) s.box([x + e - 2, 64, z + 3], [x + e + 2, 76, z + 9], green);
  const pins = [-24, 0, 24].map(e => [x + e, 118, z - 10]);
  for (const p of pins) { s.cyl([p[0], 64, p[2]], [p[0], 112, p[2]], 3, paint(0x8a4a2e, { rough: 0.35 }), { n: 10 }); for (let k = 0; k < 6; k++) s.cyl([p[0], 70 + k * 6.6, p[2]], [p[0], 72 + k * 6.6, p[2]], 6.4, paint(0x8a4a2e, { rough: 0.3 }), { n: 12, r1: 3.4 }); s.cyl([p[0], 112, p[2]], [p[0], 118, p[2]], 1.6, C.shaft, { n: 8 }); }
  // Oslony szyn od generatora: wychodza z hali i schodza do transformatora.
  c.busbars = (i, y) => { for (const e of [-22, 0, 22]) s.tube(path([[x + e, y, -8], [x + e, y + 34, -8], [x + e, y + 34, z + 14], [x + e, 60, z + 14]], 14), 6, C.white.k ? paint(0xb9bec0, { rough: 0.4, metal: 0.5, tex: TEX.steel }) : C.clad, { n: 12 }); };
  // Bramka i slup kratowy.
  const zg = Math.max(z - 72, z0 + 40), top = 190; for (const e of [-52, 52]) mast(s, x + e, zg, top, 9); s.bar([x - 58, top - 4, zg], [x + 58, top - 4, zg], 6, C.steel);
  const wire = (a, b, sag) => { let p = a; for (let k = 1; k <= 7; k++) { const t = k / 7, q = vec.add(a, vec.sub(b, a), t); q[1] -= sag * 4 * t * (1 - t); s.bar(p, q, 1.1, C.black); p = q; } };
  const string = p => { for (let k = 0; k < 5; k++) s.cyl([p[0], p[1] - k * 3.4, p[2]], [p[0], p[1] - k * 3.4 - 2, p[2]], 3, paint(0x9fd0c8, { rough: 0.15 }), { n: 8 }); };
  const ends = [-34, 0, 34].map(e => [x + e, top - 26, zg]);
  ends.forEach((p, k) => { string([p[0], top - 8, zg]); wire(pins[k], p, 6); });
  c.yard = ends.map(p => [p[0], p[1] + 8, p[2]]);
  // Drugi slup przy krawedzi: na stole linia urywa sie razem z makieta.
  s = stage;
  const xp = x + (x > 0 ? -1 : 1) * 250, zp = z0 + 52, h = 300; mast(s, xp, zp, h, 13); for (const [y, l] of [[h - 40, 52], [h - 84, 66]]) s.bar([xp - l, y, zp], [xp + l, y, zp], 5, C.steel);
  const hang = [[-48, h - 42], [48, h - 42], [-60, h - 86], [60, h - 86]]; hang.forEach(([a, y]) => string([xp + a, y, zp])); ends.forEach((p, k) => wire(p, [xp + hang[k][0], hang[k][1] - 18, zp], 26));
  for (let k = 0; k < 3; k++) { const a = [xp + hang[k][0], hang[k][1] - 18, zp], q = [a[0] - (x > 0 ? 1 : -1) * 200, a[1] + 6, zp]; if (q[0] > c.base.x0 && q[0] < c.base.x1) wire(a, q, 14); }
  c.keep = [[x - 96, x + 96, zg - 24, -hall.D], [xp - 24, xp + 24, zp - 24, zp + 24]];
}
function mast(s, x, z, h, r) {
  const at = (t, a, b) => { const k = r * (1 - 0.62 * t); return [x + a * k, h * t, z + b * k]; }, n = Math.round(h / 38);
  // Same nogi trzymaja poprzeczki i izolatory, wiec z daleka nie znikaja.
  s.with({ keep: true }, () => { for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) s.bar(at(0, a, b), at(1, a, b), 2, C.steel); });
  for (let k = 0; k < n; k++) for (const [p, q] of [[[-1, -1], [1, -1]], [[1, -1], [1, 1]], [[1, 1], [-1, 1]], [[-1, 1], [-1, -1]]]) { s.bar(at(k / n, ...p), at((k + 1) / n, ...q), 1.2, C.steel); s.bar(at((k + 1) / n, ...p), at((k + 1) / n, ...q), 1.2, C.steel); }
}

/** Zaklad w prawdziwej skali, w metrach: plan drog, plot, parking, biurowiec, magazyn i latarnie. `world.js` rysuje z tego teren. */
function plot(c, front, doors) {
  const { M } = c, U = M.unit, s = c.around, b = c.base, r = random(41), m = v => v / U, A = m(b.x0), B = m(b.x1), zf = m(front), zb = m(b.z0), box = (x0, y0, z0, x1, y1, z1, f, o) => s.box([x0 * U, y0 * U, z0 * U], [x1 * U, y1 * U, z1 * U], f, { step: 90, ...o }), cyl = (p, q, k, f, o) => s.cyl(p.map(v => v * U), q.map(v => v * U), k * U, f, o);
  const f = [A - 13, zb - 34, B + 15, zf + 31], gate = A + (B - A) * 0.34, z0 = zf + 7, z1 = z0 + 6.5, back = zb - 7;
  const S = c.site = { fence: f, gate, half: Math.max(-f[0], f[2], -f[1], 104) + 4, slabs: [], roads: [], lines: [], posts: [], trees: [], sides: [], roofs: [], line: [24, -66], knoll: { x: gate + 28, z: f[3] + 15, h: 6.5, top: 4.5 } };
  for (const h of c.houses) if (!h.low) c.feet.push([h.x0, h.x1, h.D, -h.D]);
  for (const i of M.all('containment')) if (!c.boxed) c.feet.push([i.cx - i.hw - 14, i.cx + i.hw + 14, i.hw + 14, -i.hw - 14]);
  for (const [x0, x1, e, g] of c.feet) S.slabs.push([m(x0) - 1.6, m(g) - 1.6, m(x1) + 1.6, m(e) + 1.6, 0.4]);
  // Droga dookola budynkow, dojazdy do bram i wyjazd do drogi publicznej.
  S.roads.push([A - 7, z0, B + 10, z1, 1], [A - 7, back - 6, B + 10, back, 1], [A - 7, back - 6, A - 1, z1, 1], [B + 4, back - 6, B + 10, z1, 1], { path: [[gate, z0 + 2], [gate, 97]], w: 7 });
  c.houses.filter(h => !h.low).forEach((h, i) => { const x = m(doors[i] ?? (h.x0 + h.x1) / 2); S.roads.push([x - 3.4, m(h.D) - 0.2, x + 5.4, z0 + 1, 0.5]); });
  const hall = c.houses.find(h => h.kind === 'hall'); /* Podjazd od tylu lezy przy koncu hali od strony reaktora: tam wychodzi korytarz ze spaceru, a po drugiej stronie stoi transformator. */ if (hall) { const x = m(c.tyl.x) - 3; S.roads.push([x, back - 1, x + 6, m(-hall.D), 0.5]); }
  S.lines.push({ path: [[A - 3, (z0 + z1) / 2], [B + 6, (z0 + z1) / 2]], dash: [2, 3] }, { path: [[A - 3, back - 3], [B + 6, back - 3]], dash: [2, 3] }, { path: [[gate, z1 + 2], [gate, 92]], dash: [3, 4] });
  // Parking: jeden rzad miejsc przy plocie.
  const p0 = gate + 9, n = Math.max(6, Math.min(18, Math.floor((f[2] - p0 - 5) / 2.6))), pz = f[3] - 7.5; S.roads.push([p0, pz - 6, p0 + n * 2.6, pz + 5, 0.4], [gate - 1, pz - 6, p0 + 1, pz - 1, 0.4]);
  for (let k = 0; k <= n; k++) S.lines.push({ path: [[p0 + k * 2.6, pz], [p0 + k * 2.6, pz + 5]], w: 0.13 }); const tones = [0xc9cccd, 0x2a2d31, 0x8b9094, 0xe6e6e2, 0x5b1f1c, 0x24384f, 0x6e7376, 0x3b4a3e];
  for (let k = 0; k < n; k++) if (r() < 0.62) auto(s, U, p0 + (k + 0.5) * 2.6 + (r() - 0.5) * 0.3, pz + 2.6 + (r() - 0.5) * 0.4, r() < 0.7 ? 1 : 3, tones[Math.floor(r() * 8)]);
  auto(s, U, B - 6, z0 + 1.7, 0, 0xd8d8d3); lorry(s, U, A + (B - A) * 0.12, back - 1.6); auto(s, U, gate + 1.8, 62, 1, 0x24384f);
  // Plot: slupki co trzy metry, siatka i drut u gory; brama z wartownia i szlabanem.
  const g0 = gate - 5, g1 = gate + 5; S.sides = [[[f[0], f[1]], [f[2], f[1]]], [[f[0], f[1]], [f[0], f[3]]], [[f[2], f[1]], [f[2], f[3]]], [[f[0], f[3]], [g0, f[3]]], [[g1, f[3]], [f[2], f[3]]]]; const post = paint(0x8d9291, { rough: 0.6, metal: 0.4 });
  for (const [p, q] of S.sides) { const l = Math.hypot(q[0] - p[0], q[1] - p[1]), k = Math.round(l / 3), at = (t, y) => [(p[0] + (q[0] - p[0]) * t) * U, y * U, (p[1] + (q[1] - p[1]) * t) * U]; for (let i = 0; i <= k; i++) s.bar(at(i / k, 0), at(i / k, 2.75), 0.075 * U, post); for (const y of [2.5, 2.62, 2.74]) s.bar(at(0, y), at(1, y), 0.02 * U, post); }
  for (const x of [g0, g1]) box(x - 0.2, 0, f[3] - 0.2, x + 0.2, 3, f[3] + 0.2, C.concrete); box(g1 + 0.6, 0, f[3] - 5, g1 + 4.2, 3, f[3] - 0.6, C.cream); box(g1 + 0.3, 3, f[3] - 5.4, g1 + 4.5, 3.25, f[3] - 0.2, C.roof); box(g1 + 0.56, 1.1, f[3] - 4.4, g1 + 3.4, 2.3, f[3] - 0.56, C.glass);
  s.bar([(g1 + 0.2) * U, 1.05 * U, (f[3] - 2.6) * U], [(gate - 3.6) * U, 1.05 * U, (f[3] - 2.6) * U], 0.1 * U, C.white); for (let k = 0; k < 4; k++) s.bar([(gate - 3 + k * 2) * U, 1.05 * U, (f[3] - 2.6) * U], [(gate - 2.1 + k * 2) * U, 1.05 * U, (f[3] - 2.6) * U], 0.108 * U, C.red); box(g1 + 0.05, 0, f[3] - 2.85, g1 + 0.45, 1.25, f[3] - 2.35, C.yellow);
  // Biurowiec, magazyn i zbiorniki wody za drugim pasem drogi.
  const y0 = f[1] + 5, w = Math.min(24, (B - A) * 0.34); block(c, A + 1, y0, A + 1 + w, y0 + 11, 7.2, 2, C.cream); block(c, B - w * 0.95, y0, B + 3, y0 + 13, 6.4, 1, C.white); S.slabs.push([A - 0.6, y0 - 1.4, A + 2.4 + w, y0 + 13, 0.4], [B - w * 0.95 - 1, y0 - 1, B + 4, y0 + 18, 0.4]);
  const x = A + 1 + w + 7; if (B - w * 0.95 - x > 9) for (const [k, q] of [[0, 3.6], [1, 2.6]]) { const o = [x + k * 8.4, 0, y0 + 5]; if (o[0] + q > B - w * 0.95 - 2) break; cyl(o, [o[0], 6.4 - k * 1.6, o[2]], q, C.white, { n: 40 }); cyl([o[0], 6.4 - k * 1.6, o[2]], [o[0], 7.1 - k * 1.6, o[2]], q, C.white, { n: 40, r1: 0.3 }); for (const e of [2.2, 4.2]) if (e < 6 - k * 1.6) cyl([o[0], e, o[2]], [o[0], e + 0.08, o[2]], q + 0.05, C.steel, { n: 40 }); S.slabs.push([o[0] - q - 1, o[2] - q - 1, o[0] + q + 1, o[2] + q + 1, 0.6]); }
  // Latarnie: slup 8 m i oprawa nad jezdnia.
  const lamp = (x, z, d) => { cyl([x, 0, z], [x, 8, z], 0.09, C.steel, { n: 8, r1: 0.055 }); s.bar([x * U, 7.95 * U, z * U], [x * U, 8.2 * U, (z + d * 1.6) * U], 0.07 * U, C.steel); box(x - 0.14, 8.12, z + d * 1.3, x + 0.14, 8.25, z + d * 2.05, C.frame); box(x - 0.11, 8.08, z + d * 1.35, x + 0.11, 8.13, z + d * 2, paint(0xffd9a0, { glow: 0.75 })); if (S.posts.length < 16) S.posts.push([x, 8, z + d * 1.7, 22]); };
  const q = Math.max(3, Math.min(5, Math.round((B - A) / 20))); for (let k = 0; k < q; k++) { lamp(A + (B - A) * (k + 0.5) / q, z1 + 0.9, -1); if (k % 2 === 0) lamp(A + (B - A) * (k + 0.5) / q, back - 6.9, 1); } lamp(gate + 4.4, f[3] + 8, -1); lamp(p0 + n * 0.8, pz - 6.6, 1); lamp(p0 + n * 1.9, pz - 6.6, 1); lamp(B + 11, 2, -1); lamp(A - 8, 2, 1);
  // Ludzie w prawdziwej skali.
  const o = { ...c, s }, man = (x, z, t, v) => person(o, x * U, 0, z * U, t, v); man(gate + 6.2, z1 + 3, 1); man(gate + 6.9, z1 + 3.4, 2.8, C.navy); man(p0 + 6, pz - 2, 0.2); man(g1 + 1.6, f[3] - 6, 2); if (doors[0] !== undefined) { man(m(doors[0]) + 6.6, zf + 3, 0.5); man(m(doors[0]) - 5, zf + 4.6, 2.2, C.red); }
  for (let k = 0; k < 9; k++) S.trees.push([A - 9.6, zb - 22 + k * (f[3] - zb + 14) / 9, k % 3 ? 7 : 5, k % 3 ? 0.8 : 0.62]); for (let k = 0; k < 6; k++) S.trees.push([f[2] - 3, zb - 20 + k * 11, k % 2 ? 6 : 7, k % 2 ? 0.6 : 0.8]); for (let k = 0; k < 5; k++) S.trees.push([f[0] + 6 + k * 5, f[3] - 3.4, 7, 0.55]);
  c.wide = new THREE.Box3(new THREE.Vector3((f[0] - 8) * U, -80, (f[1] - 10) * U), new THREE.Vector3((f[2] + 8) * U, Math.max(c.box.max.y, 16 * U), (f[3] + 12) * U));
}
/** Auto osobowe w prawdziwych wymiarach; `t` to cwierc obrotu. */
function auto(s, U, x, z, t, color) {
  const q = [[1, 0], [0, 1], [-1, 0], [0, -1]][t], at = (a, b, c) => [(x + a * q[0] - c * q[1]) * U, b * U, (z + a * q[1] + c * q[0]) * U], f = paint(color, { rough: 0.22, metal: 0.35 }), B = (a, b, c, d, e, g, p, o) => s.box(at(a, b, c), at(d, e, g), p, o);
  B(-2.15, 0.28, -0.86, 2.15, 0.82, 0.86, f, { bevel: 0.13 * U }); B(-1.55, 0.78, -0.74, 0.85, 1.40, 0.74, C.glass, { bevel: 0.24 * U }); B(-1.25, 1.36, -0.62, 0.45, 1.44, 0.62, f, { bevel: 0.03 * U }); for (const e of [-0.76, 0.76]) { B(-0.36, 0.8, e - 0.02, -0.27, 1.38, e + 0.02, f); }
  for (const a of [-1.33, 1.33]) for (const c of [-1, 1]) { s.cyl(at(a, 0.32, c * 0.66), at(a, 0.32, c * 0.88), 0.32 * U, C.black, { n: 14 }); s.cyl(at(a, 0.32, c * 0.87), at(a, 0.32, c * 0.895), 0.19 * U, C.steel, { n: 10 }); }
  for (const c of [-0.6, 0.6]) { B(2.1, 0.58, c - 0.18, 2.17, 0.70, c + 0.18, C.white); B(-2.17, 0.58, c - 0.18, -2.1, 0.72, c + 0.18, C.red); }
}
function lorry(s, U, x, z) {
  const B = (a, b, c, d, e, g, f, o) => s.box([(x + a) * U, b * U, (z + c) * U], [(x + d) * U, e * U, (z + g) * U], f, o), blue = paint(0x2f4a63, { rough: 0.35, metal: 0.2 });
  B(-7.5, 1.15, -1.24, 0.9, 3.85, 1.24, C.white, { bevel: 0.05 * U }); B(1.4, 0.85, -1.2, 3.5, 3.1, 1.2, blue, { bevel: 0.2 * U }); B(2.7, 1.9, -1.05, 3.54, 2.75, 1.05, C.glass); B(-7.4, 0.75, -0.5, 3.2, 1.1, 0.5, C.black); for (const a of [-6.3, -5.1, 2.4]) for (const c of [-1, 1]) s.cyl([(x + a) * U, 0.5 * U, (z + c * 0.85) * U], [(x + a) * U, 0.5 * U, (z + c * 1.2) * U], 0.5 * U, C.black, { n: 16 });
}
/** Zwykly budynek zakladowy: sciany, pasma okien, attyka, centrale na dachu i drzwi. Metry. */
function block(c, x0, z0, x1, z1, h, rows, wall) {
  const U = c.M.unit, s = c.around, r = random(Math.round(x0 * 7 + 991)), B = (a, b, d, e, g, i, f, o) => s.box([a * U, b * U, d * U], [e * U, g * U, i * U], f, { step: 90, ...o }), on = paint(0xe2a75c, { rough: 0.3, glow: 0.4 });
  B(x0 - 0.06, 0, z0 - 0.06, x1 + 0.06, 0.5, z1 + 0.06, C.dark); B(x0, 0.5, z0, x1, h, z1, wall); for (const [a, d, e, g] of [[x0 - 0.12, z0 - 0.12, x1 + 0.12, z0 + 0.2], [x0 - 0.12, z1 - 0.2, x1 + 0.12, z1 + 0.12], [x0 - 0.12, z0 + 0.2, x0 + 0.2, z1 - 0.2], [x1 - 0.2, z0 + 0.2, x1 + 0.12, z1 - 0.2]]) B(a, h, d, e, h + 0.45, g, C.frame); B(x0 + 0.2, h, z0 + 0.2, x1 - 0.2, h + 0.05, z1 - 0.2, C.roof);
  const H = (h - 0.6) / rows; for (let j = 0; j < rows; j++) { const y = 0.6 + H * j + H * 0.36, t = H * 0.46, n = Math.floor((x1 - x0 - 1) / 2.4), k = Math.floor((z1 - z0 - 1) / 2.4); for (let i = 0; i < n; i++) for (const [z, d] of [[z1, 0.04], [z0, -0.04]]) { const a = x0 + 0.5 + (x1 - x0 - 1) * (i + 0.12) / n, e = x0 + 0.5 + (x1 - x0 - 1) * (i + 0.88) / n; if (rows === 1 && i % 3) continue; B(a, y, Math.min(z, z + d), e, y + t, Math.max(z, z + d), r() < 0.3 ? on : C.glass); B(a - 0.06, y - 0.1, Math.min(z, z + d * 2.4), e + 0.06, y - 0.02, Math.max(z, z + d * 2.4), C.frame); } for (let i = 0; i < k; i++) for (const [x, d] of [[x1, 0.04], [x0, -0.04]]) { const a = z0 + 0.5 + (z1 - z0 - 1) * (i + 0.12) / k, e = z0 + 0.5 + (z1 - z0 - 1) * (i + 0.88) / k; if (rows === 1) continue; B(Math.min(x, x + d), y, a, Math.max(x, x + d), y + t, e, r() < 0.3 ? on : C.glass); } }
  const roof = { x0, x1, z0, z1, h: h + 0.05, units: [] }; c.site.roofs.push(roof); for (let k = 0; k < 2; k++) { const a = x0 + (x1 - x0) * (0.24 + k * 0.42); roof.units.push([a, z0 + 3, a + 2.2, z0 + 4.8, h + 1.3]); B(a, h, z0 + 3, a + 2.2, h + 1.3, z0 + 4.8, C.machine, { bevel: 0.05 * U }); } const d = (x0 + x1) / 2; if (rows > 1) { B(d - 1, 0.1, z1 - 0.1, d + 1, 2.4, z1 + 0.07, C.glass); B(d - 1.6, 2.6, z1, d + 1.6, 2.8, z1 + 1.5, C.frame); } else for (const e of [-5, 2]) B(d + e, 0.1, z1 - 0.1, d + e + 3.6, 4, z1 + 0.06, C.deepSiding);
}
