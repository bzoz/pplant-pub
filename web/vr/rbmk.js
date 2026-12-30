// RBMK: suchy blok grafitu z kanalami w betonowym szybie, ciezka plyta nad nim i druga pod nim, a obok walczak, pompa
// i basen na pare z zaworow. Gdzie co lezy, mowi gra (`rbmk::layout`), tu dochodzi glab. Jeden walczak i jedna pompa
// zastepuja prawdziwe cztery i osiem, a kilkanascie rurek ponad 1660. Tu jest tez to, co z tego zostaje po wybuchu.
import { GROUP as G, TEX, TAU, paint, w, vessel, ring, path, vec } from './solid.js';
import { C } from './parts.js';
import { WRECK, KIND, thrower } from './havoc.js';
import { random } from './site.js';
import { shared } from './look.js';

/** O tyle zapada sie dolna plyta: w Czarnobylu o jakies cztery metry, na rysunku tyle, ile ma miejsca. */
const SUNK = 26;
/** Tyle sekund leci gorna plyta i pod takim katem do pionu staje. */
const FLIGHT = 4.2, LEAN = 0.26;
/** Kolumny grafitu: po trzy na kazdy kanal z rurka, zeby rurka wychodzila ze srodka bloku. */
export const columns = i => 3 * Math.max(3, Math.round(2 * i.hw / 33));

/** Wymiary z gry (y w dol) na uklad makiety. */
export function body(n, X, Y) {
  const box = b => ({ x0: X(b[0]), x1: X(b[2]), y0: Y(b[3]), y1: Y(b[1]) }), at = p => [X(p[0]), Y(p[1])];
  return { ...n, drum: box(n.drum), pool: box(n.pool), annex: n.annex.map(box), pump: at(n.pump), valve: at(n.valve), header: Y(n.header), brim: Y(n.brim), reeds: n.reeds.map(r => ({ ...r, pts: r.pts.map(at) })) };
}
/** Czy ten element to blok RBMK. */
export const isBlock = i => !!i?.inner?.reeds;

/** Farby, ktorych nie ma reszta elektrowni. */
const paints = g => {
  const f = o => Object.fromEntries(Object.entries(o).map(([k, v]) => [k, w(v, g)]));
  return f({
    stone: C.concrete, fill: paint(0x8f897b, { rough: 0.95, tex: TEX.concrete }), slab: paint(0x9b8a70, { rough: 0.45, metal: 0.55, tex: TEX.steel }), core: paint(0x8a8578, { rough: 0.9, tex: TEX.concrete }),
    pipe: C.tube, clad: C.clad, steel: C.steel, vessel: C.vessel, shaft: C.shaft, blade: C.blade, motor: C.navy, copper: C.copper, yellow: C.yellow, floor: C.floor, sheet: C.dryer, frame: C.frame, rust: paint(0x5a3626, { rough: 0.9 }), black: C.black,
  });
};
/** Kawalek, ktorego przed wybuchem nie widac, a potem lezy tam, gdzie go narysowano. */
const shown = (wreck, mid, wait = 0) => ({ wreck, hidden: true, whole: true, host: undefined, keep: true, mid, land: mid, axis: [0, 1], turn: 0, hop: 0, T: 0.02, wait });
/** Kawalek, ktory zostaje na miejscu, tylko sie zapada albo gnie. */
const sunk = (mid, dy, turn, o = {}) => ({ wreck: WRECK.core, whole: true, host: undefined, mid, land: [mid[0] + (o.dx ?? 0), mid[1] - dy, mid[2]], axis: o.axis ?? [0, 1], turn, hop: 0, T: o.T ?? 0.7, wait: o.wait ?? 0.05 });

export function block(c, v, nozzle) {
  const { s, m, M } = c, B = v.inner, e = B.side, g = G.vessel, P = paints(g), k = M.find('core'), lid = M.find('lid'), T = B.wall, r = random(83), cx = v.cx;
  const h = c.houses.find(q => q.kind === 'reactor'), D = h ? h.D - c.T : v.hw + 23, edge = e > 0 ? v.x1 : v.x0, X = u => edge + e * u, wide = v.x1 - v.x0;
  const top = v.y1, torn = top - 0.17 * (v.y1 - v.y0), low = B.pool.y0 + 8, ceil = B.pool.y1, floor = ceil + 8, head = B.annex[0].y1, far = 200, back = -wide;
  const rim = B.rim, RG = (k?.hw ?? v.hw * 0.7) + rim + 3, GT = (k?.y1 ?? v.y1 - 130) + rim, sole = [v.y0, (k?.y0 ?? v.y0 + 40) - rim - 2];
  const wall = (u0, u1, y0, y1, z0, z1, f = P.stone, o = { step: 60 }) => s.box([X(u0), y0, z0], [X(u1), y1, z1], f, o);
  const cast = thrower(c, 81, [cx, top, 0], WRECK.core), lift = thrower(c, 82, [cx, top, 0], WRECK.roof), again = thrower(c, 84, [cx, top, 0], WRECK.roof), slide = { near: 20, far: 130, hop: 30, up: [1, 7], fast: [1.6, 7] }, up = { near: 30, far: 260, hop: 110, up: [5, 17], fast: [2, 9] }, high = { near: 40, far: 400, hop: 210, up: [14, 30], fast: [2, 10] };
  const chunk = (throwIt, u0, u1, y0, y1, z0, z1, dir, o, f, q) => { const a = X(u0), b = X(u1), mid = [(a + b) / 2, (y0 + y1) / 2, (z0 + z1) / 2], fate = throwIt(mid, [Math.abs(b - a), y1 - y0, z1 - z0], dir, o); s.with({ ...fate, host: undefined }, () => wall(u0, u1, y0, y1, z0, z1, f, q)); return fate; };
  /** Zlamane brzegi i prety zbrojenia, ktore odslania drugi wybuch. */
  const jag = (u, y, z, n, spread) => { for (let q = 0; q < n; q++) { const p = [X(u) + (r() - 0.5) * T * 0.5, y - 3 + 10 * r(), z + (r() - 0.5) * spread], a = 5 + 5 * r(); s.with({ ...shown(WRECK.core, p, 0.1), turn: (r() - 0.5) * 1.6 }, () => s.box(p.map((x, i) => x - [a, a * 1.5, a * 1.6][i]), p.map((x, i) => x + [a, a * 1.5, a * 1.6][i]), P.stone, { bevel: 1.5 })); if (q % 2 === 0) { const d = [p[0], p[1] + 14, p[2] + 9]; s.with(shown(WRECK.core, d, 0.1), () => { const t = [d[0] + (r() - 0.5) * 16, d[1] + 18 + 12 * r(), d[2] + (r() - 0.5) * 10]; s.bar(d, t, 1.6, P.rust); s.bar(t, [t[0] + (r() - 0.4) * 24, t[1] - 4 * r(), t[2] + 6 * r()], 1.4, P.rust); }); } } };

  // ---- Szyb, pomieszczenia obok i basen pod nimi.
  s.box([B.pool.x0, 1.7, -D], [B.pool.x1, low, D], P.stone, { step: 60, paints: { 3: P.floor } });
  s.box([B.pool.x0 + T, ceil, -D + T], [B.pool.x1 - T, floor, D - T], P.stone, { step: 60 });
  wall(back, back + T, low, torn, -D, D);
  // W elektrowni, po ktorej sie chodzi, sa w tej scianie drzwi do pompy i do walczaka.
  const drzwi = c.blokDrzwi = c.zgodna ? [[floor, 150], [top - 68, 196]].map(([y, z]) => ({ y, z0: z, z1: z + 36 })) : null;
  if (drzwi) { let y = low; for (const d of drzwi) { wall(far - T, far, y, d.y, -D, D); wall(far - T, far, d.y, d.y + 46, -D, d.z0); wall(far - T, far, d.y, d.y + 46, d.z1, D); y = d.y + 46; } wall(far - T, far, y, head - 8, -D, D); } else wall(far - T, far, low, head - 8, -D, D);
  wall(back + T, far - T, low, torn, -D, -D + T); wall(0, far - T, torn, head - 8, -D, -D + T); wall(0, far - T, low, head - 8, D - T, D);
  wall(-T, 0, floor, torn, -D + T, D - T);
  // Przod szybu peka tam, gdzie wybuch wyrywa tez sciane budynku: z zewnatrz widac, co plonie w srodku.
  const n = 5, bay = (wide - T) / n, keep = [torn, 330, 250, 330, torn];
  for (let q = 0; q < n; q++) { const a = back + T + (bay - T / n) * q, b = a + bay - T / n, y = Math.max(floor, top - (480 - keep[q]) * (top - v.y0) / 340); wall(a, b, low, y, D - T, D); if (y < torn) chunk(cast, a, b, y, torn, D - T, D, [0, 0.2, 1], slide); chunk(cast, a, b, torn, top, D - T, D, [0, 0.2, 1], slide); chunk(cast, a, b, torn, top, -D, -D + T, [0, 0.6, -1], up); }
  for (let q = 0; q < 3; q++) { const z0 = -D + T + (2 * D - 2 * T) * q / 3, z1 = z0 + (2 * D - 2 * T) / 3; chunk(cast, back, back + T, torn, top, z0, z1, [-e, 0.6, 0], up); chunk(cast, -T, 0, torn, head - 8, z0, z1, [e, 0.8, 0], up); }
  jag(back + T / 2, torn, 0, 6, 1.6 * D); jag(-T / 2, torn, 0, 6, 1.6 * D); jag(back + T / 2, torn, -8, 2, 10); jag(-T / 2, torn, -8, 2, 10);
  // Strop pod walczakiem i dach jego pomieszczenia: wybuch zrywa polowe od strony reaktora.
  wall(0, far - T, top - 76, top - 68, -D + T, D - T, P.stone, { step: 60, paints: { 3: P.floor } });
  for (let q = 0; q < 3; q++) for (let j = 0; j < 3; j++) chunk(cast, 37 * q, 37 * (q + 1), head - 8, head, -D + 2 * D * j / 3, -D + 2 * D * (j + 1) / 3, [0, 1, 0], up, P.stone);
  wall(111, far, head - 8, head, -D, D);
  for (const z of [-90, -34, 26]) s.with(shown(WRECK.core, [X(108), head - 4, z], 0.1), () => { const a = [X(112), head - 4, z]; s.bar(a, [X(92), head - 12 - 6 * r(), z + 8], 1.6, P.rust); s.bar([X(92), head - 12, z + 8], [X(80 + 9 * r()), head - 26, z + 12], 1.4, P.rust); });
  // Woda w basenie; jej lustro i pecherze zaleza od zaworow.
  const pad = () => { while ((c.free + c.drives.length) % 4) c.drive(() => 0); }, bowl = (f, warm, boil) => { pad(); const at = c.drive(f); c.drive(warm); c.drive(boil); c.drive(() => 0); return at; };
  c.water({ shape: 1, x: (B.pool.x0 + B.pool.x1) / 2, y0: low, y1: ceil, R: (B.pool.x1 - B.pool.x0) / 2 - T, D: D - T, r: 0, at: bowl(() => M.floor - B.brim, () => 0.12, S => 0.6 * S[59]), group: g });

  // ---- Oslona boczna, obudowa grafitu i dwie plyty.
  const inn = [X(back + T), X(-T)].sort((a, b) => a - b);
  if (k) {
    c.plate(s, inn[0] + 0.3, inn[1] - 0.3, -D + T + 0.3, D - T - 0.3, sole[1] + 0.5, GT, P.fill, P.fill, { x: k.cx, r: RG + 1 });
    s.revolve(ring(RG - 3, RG, sole[1], GT + 1), P.steel, { o: [k.cx, 0, 0], n: 56, step: 60 });
  }
  const R1 = (inn[1] - inn[0]) / 2 - 1, my = (sole[0] + sole[1]) / 2;
  s.with(sunk([cx, my, 0], SUNK, e * 0.07), () => { s.revolve(vessel(R1, sole[0], sole[1], 2, 4, 1), P.slab, { o: [cx, 0, 0], n: 56, step: 60 }); s.revolve([[0, sole[0] + 4.1], [R1 - 4.1, sole[0] + 4.1], [R1 - 4.1, sole[1] - 4.1], [0, sole[1] - 4.1]], P.core, { o: [cx, 0, 0], n: 56, step: 60 }); });
  // Krzyz pod dolna plyta: naprawde tez zgniotl go wybuch.
  for (const [x, z, q] of [[-92, -62, 1], [92, -62, -1], [-30, -96, 1], [30, -96, -1], [-92, 62, -1], [92, 62, 1]]) { const p = [cx + x, (floor + sole[0]) / 2, z]; s.with(sunk(p, (sole[0] - floor) / 2 - 7, q * 1.35), () => { s.box([p[0] - 9, floor, z - 2], [p[0] + 9, sole[0] - 0.1, z + 2], P.steel); s.box([p[0] - 2, floor, z - 9], [p[0] + 2, sole[0] - 0.1, z + 9], P.steel); }); }

  // ---- Rury: ta sama droga i ta sama woda co w grze.
  const reed = (part, q = 0) => B.reeds.find(o => o.part === part && o.n === q), hide = { heads: [], foot: [] };
  /** Rura `pts` z woda ze stanu `at`, zaczynajaca sie `s0` od poczatku drogi, ktora zna model. */
  const run = (o, pts, s0, coat, f, q = {}) => {
    const way = path(pts.map(p => p.length > 2 ? p : [...p, 0]), o.w, { arcs: q.arcs ?? 5, step: 60, arc: q.arc }), t = q.back ? o.len - s0 - way.flat : s0; way.s = way.s.map(d => d + t);
    s.with(q.fate ?? c.s.fate, () => s.tube(way, o.w / 2 + coat, f, { n: q.n ?? 16 })); const b = { way, half: o.w / 2 - 0.2, at: q.at ?? o.at, len: o.len, group: g, order: o.w, coat }; c.ribbons.push(b); return way;
  };
  const collar = (p, d, rr, f = P.steel) => s.cyl(vec.add(p, d, -2.5), vec.add(p, d, 2.5), rr, f, { n: 18 });
  const [px, py] = B.pump, dy = (B.drum.y0 + B.drum.y1) / 2, fall = reed('fall'), main = reed('main'), cut = X(-T - 8);
  run(fall, [...fall.pts.slice(0, -1), [px + e * 15, py]], 0, 3, P.clad, { n: 20 }); collar([fall.pts[0][0], B.drum.y0 - 6, 0], [0, 1, 0], fall.w / 2 + 7); collar([px + e * 30, py, 0], [1, 0, 0], fall.w / 2 + 7);
  run(main, [[px, py - 15], [px, B.header], [cut, B.header]], 15, 2.6, P.clad); collar([px, py - 30, 0], [0, 1, 0], main.w / 2 + 6);
  // Kolektor pod reaktorem zgniata dolna plyta: z wody w nim zostaje tylko kawalek przy pompie.
  const tail = c.records + c.used++ * 12, end = main.pts.at(-1), mid = [(cut + end[0]) / 2, B.header, 0];
  run(main, [[cut, B.header], end], 0, 2.6, P.clad, { back: true, at: tail, fate: sunk(mid, B.header - floor - 5, -e * 0.03, { T: 0.6 }) });
  // Rura zrzutowa omija od tylu rure z woda zasilajaca, ktora w tym miejscu wchodzi do walczaka.
  for (const q of [0, 1]) { const o = reed('dump', q); let pts = o.pts.map(p => [...p, 0]); if (!q) { const [a, b, k, d] = pts, t = v.sockets[2]?.at[1] ?? dy; pts = [a, b, k, [d[0], t + 24, 0], [d[0], t + 24, -30], [d[0], t - 28, -30], [d[0], t - 28, 0], d]; } run(o, pts, 0, 2.2, P.pipe, { n: 12, arc: q ? undefined : 11 }); }

  // Kanaly: rurka od dolu z kolektora i druga od gory do walczaka. Za plaszczyzna ciecia stoja nastepne rzedy.
  const all = B.reeds.filter(o => o.part === 'head').length, [dx0, dx1] = [B.drum.x0, B.drum.x1], DR = (B.drum.y1 - B.drum.y0) / 2, step = k ? 2 * k.hw / all : 33, near = e > 0 ? dx0 : dx1; let turn = 0;
  const stub = (p, d, bend, wreck, f = P.pipe, into = s) => { const a = vec.add(p, d, 11 + 12 * r()), b = vec.add(a, vec.unit(vec.add(d, bend)), 7 + 8 * r()); into.with(shown(wreck, p), () => { into.cyl(p, a, 3.2, f, { n: 7 }); into.cyl(a, b, 2.7, f, { n: 7 }); }); };
  for (let row = 0; row < 4; row++) for (let q = 0; q < all; q++) {
    const up_ = reed('head', q), foot = reed('foot', q), x = up_.pts[0][0], z = -step * row, y = up_.pts[1][1]; if (Math.hypot(x - cx, z) > (k?.hw ?? 100) * 1.03) continue;
    const E = up_.pts[2][0], swing = pts => { const lo = [0, 1, 2].map(i => Math.min(...pts.map(p => p[i]))), hi = [0, 1, 2].map(i => Math.max(...pts.map(p => p[i]))); const mid = lo.map((a, i) => (a + hi[i]) / 2), size = hi.map((a, i) => Math.max(6, a - lo[i])); let fate = lift(mid, size, [0, 1, 0], high);
      // Na makiecie bywa ciasno: dluga rurka bez miejsca na trawie zostalaby w powietrzu, wiec kladzie sie na innych.
      for (let n = 1; n < 5 && fate.land === mid; n++) fate = { ...again(mid, size.map(a => a * 0.6 ** n), [0, 1, 0], high), far: fate.far };
      return { ...fate, host: undefined }; };
    if (!row) {
      run(up_, up_.pts, 0, 1.2, P.pipe, { arcs: 3, n: 8, fate: swing(up_.pts.map(p => [...p, 0])) }); hide.heads.push(up_.at); stub([E - e * 3, y, 0], [-e, 0, 0], [0, 0.9 * (r() - 0.7), 0.5 * (r() - 0.5)], WRECK.roof);
      const p = [x, (foot.pts[0][1] + foot.pts[1][1]) / 2, 0]; run(foot, foot.pts, 0, 1.2, P.pipe, { n: 8, fate: sunk(p, SUNK + 6, e * (q % 2 ? 0.5 : -0.4), { T: 0.5 }) }); hide.foot.push(foot.at);
    } else {
      // Dalsze rzedy skrecaja do walczaka kawalek za blizszymi, wiec sie z nimi nie krzyzuja.
      const xe = near + e * (B.bend + 7 * turn++), zr = -Math.sqrt(Math.max(0, DR * DR - (y - dy) ** 2)), pts = [[x, (lid?.y1 ?? GT) - 1, z], [x, y, z], [xe, y, z], [xe, y, zr + 3]];
      s.with(swing(pts), () => s.tube(path(pts, 4, { arcs: 3, step: 80 }), 3.1, P.pipe, { n: 6 })); if (turn % 2) stub([xe, y, zr], [0, 0, -1], [0.5 * (r() - 0.5), 0.6 * (r() - 0.6), 0], WRECK.roof);
      const p = [x, (B.header + sole[0]) / 2, z]; s.with(sunk(p, SUNK - 4, (r() - 0.5) * 1.4, { T: 0.5 }), () => s.cyl([x, B.header, z], [x, sole[0] + 1, z], 3.1, P.pipe, { n: 6 }));
      if (row === 1) { const deep = Math.sqrt(Math.max(0, (k?.hw ?? 100) ** 2 - (x - cx) ** 2)), u = [x, B.header, -deep / 2]; s.with(sunk(u, B.header - floor - 5, 0, { T: 0.6 }), () => { s.cyl([x, B.header, 0], [x, B.header, -deep], 5, P.clad, { n: 10 }); s.cyl([x, B.header, -8], [x, B.header, -13], 8, P.steel, { n: 14 }); }); }
    }
  }

  // ---- Walczak: lustro wody, pod nim sito, nad nim osuszacz, a na wierzchu krocce.
  const o = [0, dy, 0], len = dx1 - dx0;
  s.revolve(vessel(DR, dx0, dx1, B.bend, B.skin, 7), P.vessel, { o, axis: 'x', n: 44, step: 30 });
  for (const t of [0.25, 0.5, 0.75]) s.revolve(ring(DR - 1, DR + 1.8, dx0 + len * t - 3, dx0 + len * t + 3), P.clad, { o, axis: 'x', n: 44 });
  { const x = e > 0 ? dx1 : dx0; s.cyl([x - e * 4, dy, 0], [x + e * 3, dy, 0], 13, P.vessel, { n: 24 }); s.cyl([x + e * 3, dy, 0], [x + e * 5.5, dy, 0], 15.5, P.steel, { n: 24 }); for (let q = 0; q < 10; q++) { const a = TAU * q / 10; s.cyl([x + e * 5.5, dy + 13 * Math.cos(a), 13 * Math.sin(a)], [x + e * 8, dy + 13 * Math.cos(a), 13 * Math.sin(a)], 1.3, P.shaft, { n: 6 }); } }
  s.box([dx0 + 26, dy - 12.6, -22], [dx1 - 26, dy - 11.2, 22], P.sheet); s.box([dx0 + 30, dy + 18.8, -19], [dx1 - 30, dy + 21.6, 19], P.sheet); for (let x = dx0 + 34; x < dx1 - 32; x += 11) s.box([x - 1, dy + 13, -19], [x + 1, dy + 18.7, 19], P.sheet);
  c.water({ shape: 2, x: (dx0 + dx1) / 2, y0: B.drum.y0 + B.skin, y1: B.drum.y1 - B.skin, R: len / 2 - B.skin, D: DR - B.skin, r: B.bend - B.skin, at: v.at, group: g });
  for (const u of [48, 110]) s.box([X(u) - 9, top - 68.1, -27], [X(u) + 9, B.drum.y0 + 9, 27], P.steel, { bevel: 2 });
  for (const q of v.sockets) if (q.pipe) nozzle(c, q, g);
  { const q = v.sockets[2]; s.cyl([e > 0 ? dx1 - 3 : dx0 + 3, q.at[1], 0], [(e > 0 ? dx1 : dx0) + e * 7, q.at[1], 0], (q.pipe ?? q.bore) / 2 + 6, P.vessel, { n: 18 }); }

  // ---- Pompa obiegowa: korpus, a nad nim silnik z kolem zamachowym, ktore po zaniku pradu jeszcze chwile kreci pompa.
  const PO = [px, py, 0], base = py + 43, mt = base + 64, ground = c.under(px, py - 20) > floor ? c.under(px, py - 20) : floor;
  s.revolve(vessel(23, -18, 18, 13, 5), P.vessel, { o: PO, n: 32 }); s.revolve(ring(8, 27, 15, 19), P.vessel, { o: PO, n: 32 }); for (let q = 0; q < 12; q++) { const a = TAU * (q + 0.5) / 12; s.cyl([px + 24 * Math.cos(a), py + 19, 24 * Math.sin(a)], [px + 24 * Math.cos(a), py + 23, 24 * Math.sin(a)], 1.5, P.shaft, { n: 6 }); }
  s.revolve(ring(5, 11, 19, 32), P.steel, { o: PO, n: 20 }); for (const a of [0.8, 2.35, 3.95, 5.5]) s.bar([px + 19 * Math.cos(a), py + 19, 19 * Math.sin(a)], [px + 19 * Math.cos(a), base, 19 * Math.sin(a)], 4, P.frame); s.revolve(ring(5, 24, 43, 47), P.steel, { o: PO, n: 28 });
  s.revolve([[13, base + 4], [18, base + 4], [18, mt], [6, mt], [6, mt - 4], [13, mt - 4]], P.motor, { o: [px, 0, 0], n: 28 }); s.revolve(ring(9, 12.9, base + 10, mt - 10), P.copper, { o: [px, 0, 0], n: 24 });
  for (let q = 0; q < 16; q++) { const a = TAU * q / 16; s.bar([px + 18.6 * Math.cos(a), base + 9, 18.6 * Math.sin(a)], [px + 18.6 * Math.cos(a), mt - 5, 18.6 * Math.sin(a)], 1.8, P.motor); }
  for (const a of [0.8, 2.35, 3.95, 5.5]) s.bar([px + 17 * Math.cos(a), py - 8, 17 * Math.sin(a)], [px + 23 * Math.cos(a), ground, 23 * Math.sin(a)], 5, P.frame);
  m.aim(px, 0, 4, c.drive((S, dt, was) => (was + S[32] * dt * 0.075) % TAU));
  m.cyl([px, py - 6, 0], [px, mt + 4, 0], 3, P.shaft, { n: 12 }); m.revolve(ring(3, 8.6, base + 12, mt - 12), P.steel, { o: [px, 0, 0], n: 20 }); m.revolve(ring(2, 15, -7, -5), P.blade, { o: PO, n: 28 }); m.revolve(ring(3, 21, mt + 4, mt + 9), P.yellow, { o: [px, 0, 0], n: 32 });
  for (let q = 0; q < 6; q++) { const a = TAU * q / 6; m.bar([px + 4 * Math.cos(a), py, 4 * Math.sin(a)], [px + 15 * Math.cos(a + 0.6), py, 15 * Math.sin(a + 0.6)], 1.8, P.blade, 10); m.box([px + 12 * Math.cos(a) - 2.4, mt + 9, 12 * Math.sin(a) - 2.4], [px + 12 * Math.cos(a) + 2.4, mt + 11, 12 * Math.sin(a) + 2.4], P.black); }
  c.water({ shape: 0, x: px, y0: py - 13, y1: py + 13, R: 18, r: 8, at: bowl(S => S[fall.at + 6] > 1 ? -1e5 : 1e5, S => S[fall.at + 2], () => 0), group: g });
  c.led([px + e * 20, mt + 2, 8], c.drive(S => S[32] > 20 ? 1 : 0));

  // ---- Zawor bezpieczenstwa i rura z dziurkami, ktora wypuszcza pare pod woda.
  const [vx, vy] = B.valve, bar = reed('dump', 1).pts, low_ = bar[1][1];
  s.revolve([[4.8, -14], [10, -14], [13, -7], [13, 7], [10, 14], [4.8, 14]], P.vessel, { o: [vx, vy, 0], n: 20 }); for (const d of [-14, 14]) collar([vx, vy + d, 0], [0, 1, 0], 14, P.vessel);
  s.cyl([vx, vy, -10], [vx, vy, -19], 8, P.vessel, { n: 16 }); for (let q = 0; q < 5; q++) s.revolve(ring(5, 8, 0, 2.4), q % 2 ? P.yellow : P.copper, { o: [vx, vy, -22.4 - 4 * q], axis: 'z', n: 14 }); s.cyl([vx, vy, -41], [vx, vy, -45], 10, P.steel, { n: 16 }); for (const x of [-9, 9]) s.bar([vx + x, vy, -18], [vx + x, vy, -44], 2, P.steel);
  c.led([vx, vy + 17, -30], c.drive(S => S[59] > 0.05 ? 1 : 0));
  const jets = []; for (let q = 0; q < 9; q++) { const x = vx + (bar[2][0] - vx) * (q + 0.6) / 9; jets.push(x); s.cyl([x, low_ - 7, 0], [x, low_ - 12, 0], 3, P.pipe, { n: 8, r1: 4.4 }); }

  // ---- Podloga hali z klockow: pod kazdym konczy sie kanal. Srodek wyrywa para, a brzegi drugi wybuch.
  const zs = [-D + T, -100, -34, 34, 100, D - T], us = [0, 0.14, 0.38, 0.62, 0.86, 1].map(t => back + T + (wide - 2 * T) * t), fates = [];
  for (let a = 0; a < 5; a++) for (let b = 0; b < 5; b++) { const inside = a > 0 && a < 4 && b > 0 && b < 4; fates.push({ lo: [Math.min(X(us[a]), X(us[a + 1])), zs[b]], hi: [Math.max(X(us[a]), X(us[a + 1])), zs[b + 1]], f: chunk(inside ? lift : cast, us[a], us[a + 1], top - B.rim, top, zs[b], zs[b + 1], [0, 1, 0], inside ? high : up, P.stone, { paints: { 3: P.floor } }) }); }
  const kinds = [P.steel, P.clad, P.clad, w(C.motor, g), w(C.red, g), P.yellow, w(C.navy, g)], N = 13, RC = Math.min(R1, D - T) * 0.86, d = 2 * RC / N;
  for (let a = 0; a < N; a++) for (let b = 0; b < N; b++) {
    const x = cx + (a + 0.5 - N / 2) * d, z = (b + 0.5 - N / 2) * d; if (Math.hypot(x - cx, z) > RC) continue; const q = (a * 7 + b * 13 + a * b * 3) % 11, f = fates.find(o => x >= o.lo[0] && x <= o.hi[0] && z >= o.lo[1] && z <= o.hi[1]);
    s.with(f ? { ...f.f, host: undefined } : null, () => s.box([x - d * 0.45, top, z - d * 0.45], [x + d * 0.45, top + 3 + (q % 3), z + d * 0.45], kinds[q < 5 ? 1 : q - 4] ?? P.steel));
  }
  // Napedy pretow jak na schemacie: zolty trzon od gornej plyty przez podloge hali, a na nim zolta glowica.
  if (c.zgodna && k) { const nb = columns(k), p = 2 * k.hw / nb; for (let a = 2; a < nb - 1; a += 3) for (const b of [0, -3, -6]) { const x = k.x0 + p * (a + 0.5), z = b * p - (b ? 0 : 5); if (Math.hypot(x - k.cx, z) > k.hw * 1.02 - p) continue; const f = fates.find(o => x >= o.lo[0] && x <= o.hi[0] && z >= o.lo[1] && z <= o.hi[1]); s.with({ ...f?.f, host: undefined, keep: true }, () => { s.cyl([x, lid?.y1 ?? GT, z], [x, top - B.rim, z], 1.5, P.yellow, { n: 8 }); s.box([x - 3.6, top, z - 3.6], [x + 3.6, top + 11, z + 3.6], P.yellow); s.box([x - 2, top + 11, z - 2], [x + 2, top + 14, z + 2], P.black); }); } }
  // Swiatla w pomieszczeniach, do ktorych nie dochodzi dzien.
  const lit = w(C.lit, g); for (const [x, y, z, reach] of [[cx, top - 14, -70, 260], [X(60), top - 80, -90, 330], [X(150), top - 80, -90, 300], [X(100), head - 12, -90, 240], [cx - 70, sole[0] - 3, -128, 200], [cx + 70, sole[0] - 3, -128, 200], [X(110), ceil - 3, -110, 240], [cx, ceil - 3, -110, 260]]) c.lamp([x, y, z], reach, [0.62, 0.54, 0.40], lit, [18, 2.4, 5]);

  // Dziura, ktora stopione paliwo wypala w stropie nad basenem.
  m.aim(0, 0, 2, c.drive(S => S[33] > 0.5 ? 0 : -1e5)); m.cyl([cx, ceil - 0.6, 0], [cx, floor + 0.6, 0], 21, P.black, { n: 24 });

  c.body = {
    calm: FLIGHT + 2,
    // Para i krople zostaja w swoim pomieszczeniu: w basenie, przy walczaku i nad plyta. Dwa ostatnie otwiera wybuch.
    cages: [[B.pool.x0 + T, B.pool.x1 - T, low, ceil, false], [Math.min(X(0), X(far - T)), Math.max(X(0), X(far - T)), top - 68, head - 8, true], [...inn, lid?.y1 ?? GT, top - rim, true]].map(([x0, x1, y0, y1, big]) => ({ x0: x0 + 2, x1: x1 - 2, D: D - T - 2, y0, y1, group: g, big })), bed: sole[1] - SUNK, R: RG - 6, pit: { cx, y0: sole[1] - 11, hw: RG + 6, r: 50 }, tub: { floor: low, line: B.brim }, tip: [cx - 24 * e, torn - 30],
    /** O ile nad podloga hali wystaje dach nad walczakiem. */
    raised: x => (x - edge) * e > -4 && (x - edge) * e < far ? head - top : 0,
    hits: [[B.drum, DR], [{ x0: px - 24, x1: px + 24, y0: py - 20, y1: mt + 10 }, 24], [{ ...B.pool, y0: low }, D - T], [{ x0: vx - 15, x1: vx + 15, y0: vy - 16, y1: vy + 16 }, 46]].map(([b, z], q) => ({ id: B.ids?.[q], kind: 'vessel', group: g, bowl: q === 2, lo: [b.x0, b.y0, -z], hi: [b.x1, b.y1, z] })),
    /** Po kazdej klatce: co ze stanu modelu przestaje obowiazywac, gdy blok jest rozerwany. `h` to `Havoc`. */
    step(S, dt, h, lid, ruin) {
      const W = shared.uWreck.value, p = h.puffs, rate = n => n * dt; if (lid && W[3] < 0) W[3] = 0;
      for (let q = 0; q < 12; q++) S[tail + q] = S[main.at + q];
      if (lid) for (const a of hide.heads) S[a + 11] = 2; if (ruin) { S[tail + 11] = 2; for (const a of hide.foot) S[a + 11] = 2; }
      if (c.pile) { const t = ruin ? Math.min(1, W[2] / 0.7) : 0, y = -SUNK * t * t; if (c.pile.position.y !== y) { c.pile.position.y = y; c.pile.updateMatrix(); } }
      // Para z zaworu wychodzi dziurkami pod woda i tam sie skrapla.
      if (S[59] > 0.02 && !ruin) for (const x of jets) p.puff(KIND.BUBBLE, rate(16 * Math.min(1, S[59] + 0.2)), { at: [x, low_ - 13, -3], wide: 7, high: 2, v: [0, -50, 4], spread: 60, size: 3.2, life: 1.6, cage: 0, top: B.brim - 1 });
      // Z urwanych rurek przy walczaku bije para, dopoki ma skad.
      if (lid && W[3] < 3) p.puff(KIND.STEAM, rate(70 * Math.exp(-W[3])), { at: [near - e * 14, dy + 6, -12], wide: 4, high: 14, deep: 26, v: [-e * 420, 120, 0], spread: 120, size: 13, life: 1.5 });
      // Dwa tysiace ton spada z powrotem do szybu.
      if (ruin && W[2] >= FLIGHT && !h.was.slam) { h.was.slam = true; const at = [cx - 24 * e, torn, 0]; h.shake = Math.max(h.shake, 1.1); h.say('rumble', 1.8, 95, 0.02, 4); h.say('pekniecie', 0.9, 0.35); h.say('jek_stali', 0.6, 0.5, 0.3); p.puff(KIND.DUST, 46, { at, wide: v.hw, high: 14, v: [0, 190, 0], spread: 260, size: 30, life: 3.2 }); p.puff(KIND.SPARK, 150, { at, wide: v.hw * 0.7, high: 20, v: [0, 360, 0], spread: 420, size: 1.9, life: 2.2, heat: 1 }); p.puff(KIND.BLAZE, 26, { at, wide: v.hw * 0.6, high: 20, v: [0, 330, 0], spread: 160, size: 40, life: 1.5, heat: 1 }); }
    },
  };
}

/**
 * Gorna plyta, w Rosji nazywana Jelena: dwa tysiace ton stali i betonu. Pierwszy wybuch ja unosi i zrywa wszystkie rurki, drugi
 * wyrzuca w powietrze, a ona obraca sie i wraca na sztorc do szybu. Tak stoi do dzis, pochylona o jakies 15 stopni.
 */
export function elena(c, i) {
  const { m, M } = c, B = M.find('vessel').inner, e = B.side, P = paints(G.vessel), R = i.hw, H = i.y1 - i.y0, U = M.unit, W = shared.uWreck.value, r = random(87), at = [i.cx, i.y0, 0];
  const end = TAU + e * (Math.PI / 2 - LEAN), dx = -24 * e, n = 2 * (1 - Math.cos(end)), to = [i.cx + dx * (1 - Math.cos(end)) / n, i.cy + dx * Math.sin(end) / n], K = 9.81 * U * FLIGHT * FLIGHT / 2;
  let from = null; const loose = S => 0.45 * S[56], rise = S => Math.min(S[19] * U, 12 * H), sway = t => 0.05 * Math.exp(-2.4 * t) * Math.cos(9 * t);
  m.aim(...to, 3, c.drive(S => { const t = W[2]; if (t < 0) { from = [rise(S), loose(S)]; return from[0]; } from ??= [0, 0]; const s = Math.min(1, t / FLIGHT), y = c.body ? c.body.tip[1] - i.cy : 0; return from[0] + (y - from[0]) * s + K * s * (1 - s); }));
  c.drive(S => { const t = W[2]; if (t < 0 || !from) return loose(S); const s = Math.min(1, t / FLIGHT); return from[1] + (end - from[1]) * s + (s < 1 ? 0 : e * sway(t - FLIGHT)); });
  // Stalowa puszka z zebrami, a w srodku beton z serpentynitem.
  m.revolve(vessel(R, 0, H, 3, 5, 1), P.slab, { o: at, n: 64, step: 40 }); m.revolve([[0, 5.1], [R - 5.1, 5.1], [R - 5.1, H - 5.1], [0, H - 5.1]], P.core, { o: at, n: 64, step: 40 });
  for (const y of [4, H - 8]) m.revolve(ring(R - 1, R + 2.5, y, y + 4), P.steel, { o: at, n: 64 });
  // Po zerwaniu sterczy z niej las rurek: gora wygiete kawalki od walczaka, dolem resztki kanalow.
  const d = 2 * R * 0.80 / 9; for (let a = 0; a < 9; a++) for (let b = 0; b < 9; b++) {
    const x = (a - 4) * d + (r() - 0.5) * 6, z = (b - 4) * d + (r() - 0.5) * 6; if (Math.hypot(x, z) > R * 0.84) continue; const p = [i.cx + x, i.y1 - 1, z], L = 12 + 26 * r(), q = [p[0] + (r() - 0.5) * 6, i.y1 + L, z + (r() - 0.5) * 6];
    m.with(shown(WRECK.roof, p), () => { m.bar(p, q, 5, P.pipe); if (r() < 0.7) m.bar(q, [q[0] + (r() - 0.5) * 34, q[1] + 10 * r(), q[2] + (r() - 0.5) * 34], 4.4, P.pipe); if ((a + b) % 2) { const t = [p[0], i.y0 + 1, z]; m.bar(t, [t[0] + (r() - 0.5) * 10, i.y0 - 8 - 22 * r(), z + (r() - 0.5) * 10], 6.5, P.pipe); } });
  }
}
