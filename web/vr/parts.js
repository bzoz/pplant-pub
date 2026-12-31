// Modele elementow elektrowni. Rysunek z gry jest przekrojem przez srodek: zbiorniki staja sie brylami obrotowymi,
// maszyny dostaja glebokosc i szczegoly, a plaszczyzna rysunku to z = 0. Wysokosc rosnie w gore, 0 to grunt.
import { GROUP as G, TEX, TAU, paint, w, half, vessel, ring, path, vec } from './solid.js';
import { dome } from './havoc.js';
import { block, elena, isBlock } from './rbmk.js';
import { chair, block as stone, plinth, footing, exhaust, canopy } from './lwr.js';
import { equip } from './shelter.js';
import { tier } from './tier.js';
import { K } from './styl.js';

export const C = {
  concrete: paint(0xaaa79f, { rough: 0.88, tex: TEX.concrete }),
  dome: paint(0xb7b4ac, { rough: 0.85, tex: TEX.concrete, scale: 0.7 }),
  dark: paint(0x817f79, { rough: 0.9, tex: TEX.concrete }),
  floor: paint(0x949893, { rough: 0.55, tex: TEX.floor }),
  green: paint(0x8a9793, { rough: 0.55, tex: TEX.siding }),
  cream: paint(0xd0cec4, { rough: 0.6, tex: TEX.siding }),
  blueSiding: paint(0x8296a2, { rough: 0.55, tex: TEX.siding }),
  paleSiding: paint(0xb3bdc1, { rough: 0.55, tex: TEX.siding }),
  deepSiding: paint(0x5f7787, { rough: 0.55, tex: TEX.siding }),
  white: paint(0xe4e2da, { rough: 0.6, tex: TEX.siding }),
  roof: paint(0x5a5957, { rough: 0.95, tex: TEX.roof }),
  steel: paint(0x8f979d, { rough: 0.42, metal: 0.75, tex: TEX.steel }),
  vessel: paint(0x7f8b96, { rough: 0.4, metal: 0.6, tex: TEX.steel }),
  inside: paint(0xa9aeb0, { rough: 0.35, metal: 0.8, tex: TEX.steel }),
  cryo: paint(0xa9aeb0, { rough: 0.35, metal: 0.8, tex: TEX.steel }), // Wnetrze zbiornika wodoru: w low-poly niebieskie jak wodor na schemacie.
  clad: paint(0xc3c8cc, { rough: 0.34, metal: 0.85, tex: TEX.steel }),
  frame: paint(0x55646a, { rough: 0.55, metal: 0.3 }),
  machine: paint(0xb9c7c4, { rough: 0.42, metal: 0.15, tex: TEX.steel }),
  low: paint(0x9fb6c4, { rough: 0.42, metal: 0.15, tex: TEX.steel }),
  feed: paint(0x5f8f74, { rough: 0.42, metal: 0.25, tex: TEX.steel }),
  navy: paint(0x35597f, { rough: 0.4, metal: 0.2, tex: TEX.steel }),
  motor: paint(0x3f7d5b, { rough: 0.45, metal: 0.2, tex: TEX.steel }),
  yellow: paint(0xe9b11c, { rough: 0.45, tex: TEX.smooth }),
  rail: paint(0xe3b53a, { rough: 0.5, tex: TEX.smooth }),
  red: paint(0xb5301f, { rough: 0.45, tex: TEX.smooth }),
  orange: paint(0xd9692a, { rough: 0.45, tex: TEX.smooth }),
  copper: paint(0xb8622f, { rough: 0.38, metal: 0.85, tex: TEX.smooth }),
  black: paint(0x23262a, { rough: 0.6, tex: TEX.smooth }),
  plain: paint(0xa9b0b4, { rough: 0.35, metal: 0.8 }),
  dryer: paint(0x59646b, { rough: 0.5, metal: 0.4 }),
  shaft: paint(0xc9ced2, { rough: 0.22, metal: 0.95, tex: TEX.smooth }),
  blade: paint(0xd3d6d6, { rough: 0.28, metal: 0.9, tex: TEX.smooth }),
  glass: paint(0x1d2b3a, { rough: 0.1, metal: 0.0, tex: TEX.smooth }),
  lit: paint(0xffd89a, { rough: 0.5, glow: 0.55 }),
  tube: paint(0x8fa0a8, { rough: 0.3, metal: 0.85, tex: TEX.smooth }),
  graphite: paint(0x34373b, { rough: 0.7, tex: TEX.graphite }),
  lead: paint(0x34373b, { rough: 0.7, tex: TEX.graphite }), // Oslona przed promieniowaniem na statku: w low-poly szara jak na schemacie.
  tile: paint(0x9fc3cf, { rough: 0.3, tex: TEX.brick, scale: 1.2 }),
  person: paint(0xe8792b, { rough: 0.7 }), trousers: paint(0x2f3b52, { rough: 0.8 }), skin: paint(0xd9a583, { rough: 0.7 }), helmet: paint(0xf2f2ee, { rough: 0.4 }),
};
if (K) K.paleta(C);

/** Miekkie, krotkie nazwy na czesto uzywane bryly. */
const inner = (loop, list) => { const s = new Set(list); return (i, a, b) => s.has(a) && s.has(b) ? loop.in : loop.out; };
const shell = (s, out, into, a, b, o) => s.revolve([...out, ...[...into].reverse()], a, { ...o, paints: inner({ in: b, out: a }, into) });

export function bolts(s, o, axis, R, h, count, f, r = 1.6, tall = 4) {
  for (let i = 0; i < count; i++) {
    const a = TAU * (i + 0.5) / count, c = R * Math.cos(a), d = R * Math.sin(a);
    const p = axis === 'y' ? [o[0] + c, o[1] + h, o[2] + d] : axis === 'x' ? [o[0] + h, o[1] + c, o[2] + d] : [o[0] + c, o[1] + d, o[2] + h];
    const e = axis === 'y' ? [0, tall, 0] : axis === 'x' ? [tall, 0, 0] : [0, 0, tall];
    s.cyl(p, vec.add(p, e), r, f, { n: 6 });
  }
}
/** Krociec: gruby kolnierz, w ktory wchodzi rura. */
function nozzle(c, k, g, out = 12, back = 8) {
  const [x, y] = k.at, [dx, dy] = k.dir, r = (k.pipe ?? k.bore) / 2, f = w(C.vessel, g);
  if (!k.pipe) { c.s.cyl([x - dx * back, y - dy * back, 0], [x + dx * 5, y + dy * 5, 0], r + 5, f, { n: 14 }); return; }
  c.s.cyl([x - dx * back, y - dy * back, 0], [x + dx * out, y + dy * out, 0], r + 6.5, f, { n: 18 });
  c.s.cyl([x + dx * out, y + dy * out, 0], [x + dx * (out + 4), y + dy * (out + 4), 0], r + 9.5, f, { n: 18 });
}
export function person(c, x, y, z, turn = 0, vest = C.person) {
  // Nikt nie stoi w srodku zbiornika ani maszyny.
  const h = c.H / 26, bowl = ['vessel', 'pool', 'store', 'condenser', 'exchanger', 'boiler', 'tank']; if (c.M.items.some(i => bowl.includes(i.kind) && Math.abs(x - i.cx) < i.hw + 9 * h && Math.abs(z) < Math.max(i.hw, 90) + 9 * h && y < i.y1 - 2 && y + 26 * h > i.y0)) return;
  const s = c.s, u = Math.cos(turn), v = Math.sin(turn), con = !c.M.hull && c.M.find('containment'), at = (a, b, d) => [x + (a * u - d * v) * h, y + b * h, z + (a * v + d * u) * h];
  // Czlowiek znika caly, gdy noz zabierze podloge, na ktorej stoi.
  // W Czarnobylu pod golym niebem ludzie znikaja z obrazu razem z drugim wybuchem.
  s.with({ whole: true, ...(c.M.fuel === 'rbmk' ? { wreck: 1, mid: [x, y, z], land: [x, y, z], T: 0.02, hop: 0, turn: 0, far: { land: [x, -900, z] } } : null), host: con && Math.hypot(x - con.cx, z) < con.hw && y > con.y0 ? G.base : c.inside(x) || c.M.hull ? G.floor : undefined }, () => s.one(() => {
  if (tier.light) {
    for (const k of [-1, 1]) { s.cyl(at(k * 1.8, 0, 0), at(k * 1.5, 11, 0), 1.6 * h, C.trousers, { n: 6 }); s.cyl(at(k * 4, 19, 0), at(k * 5, 11, 1), 1.1 * h, vest, { n: 5 }); }
    s.cyl(at(0, 10, 0), at(0, 20, 0), 2.9 * h, vest, { n: 8, r1: 3.6 * h }); s.ball(at(0, 23, 0), 2.2 * h, C.skin, { n: 8 }); s.ball(at(0, 23.9, 0), 2.5 * h, C.helmet, { n: 8, k: [1, 0.75, 1] }); return;
  }
  // Spacer podchodzi do ludzi na dwa kroki, wiec maja kolana, lokcie i odblaski. Co drugi trzyma cos przed soba.
  const l = (a, b, r0, r1, f, n = 8) => s.cyl(at(...a), at(...b), r0 * h, f, { n, r1: r1 * h }), o = (a, r, f, n = 8, k) => s.ball(at(...a), r * h, f, { n, k }), holds = Math.sin(turn * 7 + x) > 0;
  for (const k of [-1, 1]) {
    l([k * 1.62, 0.62, -0.7], [k * 1.8, 0.55, 1.75], 0.8, 0.62, C.black); o([k * 1.8, 0.55, 1.75], 0.62, C.black, 6); o([k * 1.62, 0.7, -0.7], 0.8, C.black, 6);
    l([k * 1.6, 0.9, -0.35], [k * 1.55, 6.5, 0.3], 0.95, 1.2, C.trousers); o([k * 1.55, 6.5, 0.3], 1.21, C.trousers); l([k * 1.55, 6.5, 0.3], [k * 1.35, 12.2, 0], 1.2, 1.72, C.trousers);
    l([k * 0.95, 11.2, 0], [k * 1.35, 18.6, 0], 1.95, 2.15, vest, 10); o([k * 1.35, 18.6, 0], 2.16, vest, 10); l([k * 1.35, 18.9, 0], [k * 3.1, 18.9, 0], 1.75, 1.25, vest); for (const y of [12.6, 15.4]) l([k * (0.95 + (y - 11.2) * 0.054), y, 0], [k * (0.99 + (y - 11.2) * 0.054), y + 0.8, 0], 2.13, 2.15, C.helmet, 10);
    const front = holds || k > 0 && turn > 0, e = [k * 4.25, 14.4, front ? 0.1 : -0.35], hand = front ? [k * 2.3, 14.7, 3.9] : [k * 4.1, 10.7, 0.9]; o([k * 3.4, 18.8, 0], 1.3, vest); l([k * 3.4, 18.8, 0], e, 1.28, 0.95, vest); o(e, 0.96, vest, 6); l(e, hand, 0.95, 0.68, vest); o(hand, 0.78, C.skin, 6);
  }
  if (holds) l([-1.7, 15.2, 4.6], [1.7, 15.2, 4.6], 0.95, 0.95, C.white, 4);
  l([0, 20.1, 0], [0, 22, 0.15], 1.05, 0.95, C.skin); l([0, 20, -0.1], [0, 20.9, -0.1], 1.75, 1.25, vest); o([0, 23.1, 0.2], 1.68, C.skin, 12, [0.95, 1.16, 1]); o([0, 23, 1.85], 0.3, C.skin, 6);
  o([0, 23.9, 0], 2.05, C.helmet, 14, [1, 0.88, 1]); l([0, 23.75, 0.1], [0, 24, 0.1], 2.3, 2.15, C.helmet, 14); l([0, 23.8, 0.75], [0, 23.98, 0.75], 2.1, 1.95, C.helmet, 14);
  }));
}
/** Porecz wzdluz punktow [x, z] na wysokosci y. */
export function rail(c, y, pts, f = C.rail) {
  const h = c.H * 0.56, r = 0.016 * c.H;
  for (let i = 0; i + 1 < pts.length; i++) {
    const [a, b] = [pts[i], pts[i + 1]], L = Math.hypot(b[0] - a[0], b[1] - a[1]), n = Math.max(1, Math.round(L / (c.H * 1.1)));
    const at = (t, k) => [a[0] + (b[0] - a[0]) * t, y + k, a[1] + (b[1] - a[1]) * t];
    for (let j = 0; j <= n; j++) if (j < n || i + 2 === pts.length) c.s.bar(at(j / n, 0), at(j / n, h), r * 1.6, f);
    c.s.bar(at(0, h), at(1, h), r * 1.8, f); c.s.bar(at(0, h * 0.5), at(1, h * 0.5), r * 1.2, f);
  }
}
/** Nogi z ukosnymi stezeniami od `top` do tego, co jest pod spodem. */
export function stand(c, x0, x1, z0, z1, top, base, f = C.frame, wide = 6) {
  const h = top - base, dark = w(C.dark, G.gear);
  if (h < 3) return;
  f = w(f, G.gear);
  const xs = [x0, x1], zs = [z0, z1];
  for (const x of xs) for (const z of zs) { c.s.box([x - wide / 2, base, z - wide / 2], [x + wide / 2, top, z + wide / 2], f); c.s.box([x - wide, base, z - wide], [x + wide, base + 2, z + wide], dark); }
  const n = Math.max(1, Math.round(h / 130));
  for (let i = 0; i < n; i++) {
    const a = base + h * i / n, b = base + h * (i + 1) / n;
    for (const z of zs) { if (x1 - x0 > 14) { c.s.bar([x0, a + 3, z], [x1, b - 3, z], 2.2, f); c.s.bar([x1, a + 3, z], [x0, b - 3, z], 2.2, f); c.s.bar([x0, b - 3, z], [x1, b - 3, z], 3.2, f); } }
    for (const x of xs) { c.s.bar([x, a + 3, z0], [x, b - 3, z1], 2.2, f); c.s.bar([x, b - 3, z0], [x, b - 3, z1], 3.2, f); }
  }
}
export function ladder(c, x, z, y0, y1, side = 'x', f = C.rail) {
  const d = 4.5, at = (k, y) => side === 'x' ? [x + k * d, y, z] : [x, y, z + k * d];
  for (const k of [-1, 1]) c.s.bar(at(k, y0), at(k, y1), 1.3, f);
  for (let y = y0 + 5; y < y1; y += 9) c.s.bar(at(-1, y), at(1, y), 1, f);
}

// ---- Reaktor ---------------------------------------------------------------------------------------------------

export const PARTS = {
  vessel(c, i) {
    const g = G.vessel, s = c.s, R = i.hw, o = [i.cx, i.y0, 0], H = i.y1 - i.y0, T = 11;
    if (c.M.heavy) return calandria(c, i);
    if (isBlock(i)) return block(c, i, nozzle);
    const a = half(R, 0, H, i.r, 9), b = half(R - T, T, H - T, Math.max(i.r - T, 4), 9), k = i.r > 40, glowica = k ? c.hala?.glowica : undefined, m = glowica === undefined ? s : c.m, y = glowica === undefined ? H - Math.min(i.r, H / 3) - 4 : c.hala.flange - i.y0;
    // Pokrywa, ktora podnosi suwnica, jest osobna i ruchoma.
    if (m !== s) { const nizej = (l, r) => [...l.filter(p => p[1] < Math.min(y, H - i.r + 1)), [r, y]], wyzej = (l, r) => [[r, y], ...l.filter(p => p[1] > y)]; m.aim(0, 0, 5, glowica); shell(s, nizej(a, R), nizej(b, R - T), w(C.vessel, g), w(C.inside, g), { o, n: 64, step: 26 }); shell(m, wyzej(a, R), wyzej(b, R - T), w(C.vessel, g), w(C.inside, g), { o, n: 64, step: 26 }); }
    else shell(s, a, b, w(C.vessel, g), w(C.inside, g), { o, n: 64, step: 26 });
    if (k) {
      // Pokrywa na srubach.
      s.revolve(ring(R - 3, R + 11, y - 11, y - 1), w(C.vessel, g), { o, n: 64 });
      m.revolve(ring(R - 3, R + 11, y + 1, y + 11), w(C.vessel, g), { o, n: 64 });
      bolts(m, o, 'y', R + 6.5, y + 11, 36, w(C.shaft, g), 2, 6);
      // Mocowanie podpory pod zbiornikiem.
      s.revolve(ring(R - 3, R + 8, i.r - 8, i.r), w(C.vessel, g), { o, n: 48 });
      for (let n = 0; n < 4; n++) { const q = TAU * (n + 0.5) / 4; const p = [o[0] + (R + 3) * Math.cos(q), o[1] + i.r - 22, (R + 3) * Math.sin(q)]; s.box([p[0] - 6, p[1], p[2] - 6], [p[0] + 6, p[1] + 14, p[2] + 6], w(C.vessel, g)); }
    }
    // Napedy pretow: w PWR nad pokrywa, w BWR pod dnem.
    const below = c.M.below, n = 4, sp = R / 5.2, hd = c.M.gas || !k ? 0 : below ? 34 : Math.min(glowica === undefined ? 74 : 46, c.roomAbove(i.cx, i.y1));
    if (hd > 10) for (let x = -n; x <= n; x++) for (let z = -n; z <= n; z++) {
      const r = Math.hypot(x + 0.5, z + 0.5) * sp * 0.98;
      if (r > R * 0.62) continue;
      const dome = i.r - Math.sqrt(Math.max(0, i.r * i.r - Math.max(0, r - (R - i.r)) ** 2));
      const X = i.cx + (x + 0.5) * sp * 0.98, Z = (z + 0.5) * sp * 0.98;
      if (below) { s.cyl([X, i.y0 + dome + 5, Z], [X, i.y0 - hd * 0.55, Z], 2.2, w(C.inside, g), { n: 6 }); s.cyl([X, i.y0 - hd * 0.55, Z], [X, i.y0 - hd, Z], 3.2, w(C.navy, g), { n: 6 }); }
      else { m.cyl([X, i.y1 - dome - 5, Z], [X, i.y1 + hd * 0.72, Z], 2.4, w(m === s ? C.inside : C.yellow, g), { n: 7 }); m.cyl([X, i.y1 + hd * (m === s ? 0.2 : 0.02), Z], [X, i.y1 + hd * (m === s ? 0.62 : 0.3), Z], 3.7, w(m === s ? C.navy : C.clad, g), { n: 7 }); }
    }
    if (hd > 10 && !below && m === s) m.with({ whole: true, edge: -R * 0.5 }, () => m.revolve(ring(R * 0.66, R * 0.66 + 4, hd * 0.55, hd * 0.55 + 8), w(C.yellow, g), { o: [i.cx, i.y1, 0], n: 40 }));
    // Zaslepionego krocca na schemacie nie ma, a na pokrywie by przeszkadzal.
    for (const q of i.sockets) if (m === s || q.pipe) nozzle(c, q, g);
    c.water({ shape: 0, x: i.cx, y0: i.y0 + T, y1: i.y1 - T, R: R - T, r: Math.max(i.r - T, 4), at: glowica === undefined ? i.at : c.hala.woda(i), group: g, glow: c.zgodna ? 0.55 : 1 });
    if (c.M.below && k) innards(c, i, R - T); else seat(c, i, R - T);
  },
  core(c, i) { c.core = i; },
  lid(c, i) {
    if (isBlock(c.M.find('vessel'))) return elena(c, i);
    const m = c.m, R = i.hw, g = G.vessel, h = i.y1 - i.y0, o = [i.cx, i.y0, 0];
    // Pokrywa leci w gore i przechyla sie; oba polozenia leza w tablicy obok siebie.
    // Plyta RBMK po pierwszym spadku klinuje sie w szybie prawie pionowo, jak naprawde; w modelu podskakuje dalej na parze.
    let stuck = -1; const rbmk = c.M.fuel === 'rbmk', settle = t => rbmk && stuck >= 0 ? Math.exp(-2.6 * t) * Math.cos(9 * t) : 0;
    m.aim(i.cx, i.cy, 3, c.drive((S, dt) => { if (S[55] < 0.2) stuck = -1; else if (stuck >= 0) stuck += dt; else if (rbmk && S[55] > 1.9 && S[19] < 0.5) stuck = 0; return stuck >= 0 ? -R * 0.10 : S[19] * c.M.unit; }));
    c.drive(S => -(stuck >= 0 ? 1.31 - 0.11 * settle(stuck) : S[56]));
    m.revolve([[0, 0], [R - 6, 0], [R, 6], [R, h - 5], [R - 4, h], [0, h]], w(C.steel, g), { o, n: 64, step: 30 });
    bolts(m, o, 'y', R - 8, h, 40, w(C.shaft, g), 2, 4);
    // Czapki kanalow: kolorowa szachownica jak na podlodze hali RBMK.
    const kinds = [C.steel, C.steel, C.clad, C.navy, C.red, C.yellow, C.motor], n = R > 120 ? 21 : 9, d = (R - 20) * 2 / n;
    for (let a = 0; a < n; a++) for (let b = 0; b < n; b++) {
      const x = (a + 0.5 - n / 2) * d, z = (b + 0.5 - n / 2) * d;
      if (Math.hypot(x, z) > R - 20) continue;
      const q = (a * 7 + b * 13 + a * b * 3) % 11, f = kinds[q < 5 ? 2 : q - 4] ?? C.clad;
      m.box([i.cx + x - d * 0.44, i.y1, z - d * 0.44], [i.cx + x + d * 0.44, i.y1 + 5 + (q % 3), z + d * 0.44], w(f, g));
    }
  },
  containment(c, i) {
    const s = c.s, g = G.containment, R = i.hw, T = 16, H = i.y1 - i.y0, o = [i.cx, i.y0, 0], up = c.domeRise(i);
    // Dno i walec jak na rysunku, a nad nimi kopula: w grze zmiescil sie tylko jej poczatek.
    const pale = w(paint(0x9fa39d, { rough: 0.7, tex: TEX.concrete }), g), arc = k => { const a = Math.PI / 2 * k; return [k === 1 ? 0 : R * Math.cos(a) ** 0.86, i.y0 + H - 40 + (up + 40) * Math.sin(a)]; };
    // Kopula to osobne kliny, bo wodor moze ja rozerwac; walec pod nia stoi zawsze.
    const plaska = c.zgodna, e = H - (plaska ? 44 : 40), wall = (r, d) => [[0, d], ...half(r, d, H, 44 - d, 6).slice(1, 8), [r, e]];
    s.revolve([...wall(R, 0), ...wall(R - T, T).reverse()], w(C.dome, g), { o, n: 96, step: 44, paints: (k, a, b) => a[0] <= R - T + 0.01 && b[0] <= R - T + 0.01 && a[1] >= T && b[1] >= T ? pale : w(C.dome, g) });
    // Na schemacie obudowa ma plaski dach z zaokraglonym brzegiem.
    const line = plaska ? [...[0, 0.34, 0.67, 1].map(k => [R - 44 + 44 * Math.cos(Math.PI / 2 * k), i.y1 - 44 + 44 * Math.sin(Math.PI / 2 * k)]), ...[0.72, 0.48, 0.24, 0].map(k => [(R - 44) * k, i.y1])] : [0, 0.13, 0.27, 0.43, 0.62, 0.82, 1].map(arc);
    dome(c, i, line.map((p, k) => { const a = line[Math.max(0, k - 1)], b = line[Math.min(line.length - 1, k + 1)], n = k ? vec.unit([b[1] - a[1], a[0] - b[0], 0]) : [1, 0]; return k === line.length - 1 ? [...p, 0, 1] : [...p, n[0], n[1]]; }), T, w(C.dome, g), pale);
    // Zebra i obrecze na zewnatrz.
    for (const y of [H * 0.22, H * 0.55, H - 46]) s.revolve(ring(R - 4, R + 6, y, y + 12), w(C.concrete, g), { o, n: 96 });
    for (let k = 0; k < 8; k++) {
      const a = TAU * (k + 0.5) / 8, x = Math.cos(a), z = Math.sin(a), q = 11;
      const P = (r, t) => [i.cx + x * r - z * t, z * r + x * t];
      const l = [P(R - 4, -q), P(R + 9, -q), P(R + 9, q), P(R - 4, q)];
      column(s, l, i.y0, i.y1 - 34, w(C.concrete, g));
    }
    // Wlaz na sprzet.
    const a = -0.62, x = Math.cos(a), z = -Math.sin(a), y = i.y0 + Math.min(130, H * 0.3);
    const at = r => [i.cx + x * r, y, z * r];
    s.cyl(at(R - 6), at(R + 14), 40, w(C.concrete, g), { n: 32 }); s.cyl(at(R + 14), at(R + 19), 33, w(C.steel, g), { n: 32 });
    s.cyl(at(R + 19), at(R + 23), 8, w(C.yellow, g), { n: 12 });
    // Suwnica obrotowa pod kopula i prysznic.
    if (!plaska && (c.M.primary || up > 90)) {
      const yc = i.y1 - 26, r = R - T - 2;
      s.revolve(ring(r - 12, r, yc - 8, yc), w(C.frame, g), { o: [i.cx, 0, 0], n: 80 });
      const t = -0.5, u = [Math.cos(t), 0, Math.sin(t)];
      for (const k of [-1, 1]) { const e = [-u[2] * 16 * k, 0, u[0] * 16 * k], q = Math.sqrt(r * r - 256) - 3; s.bar([i.cx - u[0] * q + e[0], yc + 9, -u[2] * q + e[2]], [i.cx + u[0] * q + e[0], yc + 9, u[2] * q + e[2]], 9, w(C.yellow, g), 16); }
      const p = [i.cx - u[0] * r * 0.45, yc + 22, -u[2] * r * 0.45];
      s.box([p[0] - 18, p[1] - 5, p[2] - 18], [p[0] + 18, p[1] + 9, p[2] + 18], w(C.navy, g));
      s.bar([p[0], p[1], p[2]], [p[0], p[1] - 52, p[2]], 1.6, w(C.black, g)); s.box([p[0] - 6, p[1] - 62, p[2] - 6], [p[0] + 6, p[1] - 50, p[2] + 6], w(C.yellow, g));
      const ys = i.y1 + up * 0.55, rs = (R - T) * 0.62;
      s.with({ wreck: 2, whole: true, land: [i.cx + 14, i.y0 + T + 14, -6], axis: [0.8, 0.6], turn: 0.13, hop: 6, T: 1.3, wait: 0.05 }, () => s.revolve(ring(rs - 2.4, rs + 2.4, 0, 4.8), w(C.clad, g), { o: [i.cx, ys, 0], n: 48 }));
    }
    // Woda na dnie i lampy.
    c.water({ shape: 0, x: i.cx, y0: i.y0 + T, y1: i.y1, R: R - T, r: 28, at: i.at, group: g, glow: -1 });
    for (let k = 0; k < 5; k++) { const q = Math.PI + Math.PI * (k + 0.5) / 5, r = (R - T) * 0.93, p = [i.cx + r * Math.cos(q), i.y1 - 60, r * Math.sin(q)]; c.lamp(p, R * 1.25, [0.75, 0.66, 0.5], w(C.lit, g)); }
    // Kladka dookola sciany.
    if (plaska) { equip(c, i); return; }
    const yk = i.y0 + H * 0.5, rk = R - T;
    s.revolve(ring(rk - 26, rk, yk - 3, yk), w(C.frame, g), { o: [i.cx, 0, 0], n: 80 });
    const pts = []; for (let k = 0; k <= 28; k++) { const q = Math.PI * (1 + k / 28); pts.push([i.cx + (rk - 25) * Math.cos(q), (rk - 25) * Math.sin(q)]); }
    rail(c, yk, pts, w(C.rail, g)); equip(c, i);
  },
  /** Zbiornik zrzutowy PWR: lezy na podlodze obudowy. Rura z zaworu stabilizatora wchodzi od gory i konczy sie dziurkami pod woda, a obok jest krociec z membrana. */
  quench(c, i) {
    const s = c.s, g = G.gear, R = i.hh, T = i.skin, L = i.x1 - i.x0, r = R * 0.62, o = [0, i.cy, 0], X = x => x - c.M.shift, Y = y => c.M.floor - y, base = c.under(i.cx, i.y0);
    shell(s, half(R, i.x0, i.x1, r, 8), half(R - T, i.x0 + T, i.x1 - T, r - T, 8), w(C.clad, g), w(C.inside, g), { o, axis: 'x', n: 56, step: 30 });
    for (const t of [0.22, 0.78]) { const x = i.x0 + L * t; s.revolve(ring(R - 1, R + 2.5, x - 4, x + 4), w(C.steel, g), { o, axis: 'x', n: 52 }); s.box([x - 8, base, -R * 0.72], [x + 8, i.y0 + R * 0.34, R * 0.72], w(C.concrete, g)); }
    // Rura w srodku: dziurkami w dol i na boki, zeby para nie bila w sciane.
    const [a, , b] = i.sparger.map(X), y = Y(i.mouth[1]), x = X(i.mouth[0]), d = X(i.disc[0]); s.cyl([a, y, 0], [b, y, 0], 5, w(C.steel, g), { n: 14 });
    for (let q = a + 7; q < b - 4; q += 9) for (const e of [-1, 1]) s.cyl([q, y - 2.6, e * 3.2], [q, y - 4.4, e * 4.6], 1.3, w(C.black, g), { n: 6 });
    s.cyl([x, i.y1 - 4, 0], [x, i.y1 + 6, 0], 13, w(C.steel, g), { n: 24 });
    // Membrana: cienka blacha w kolnierzu. Gdy peknie, zostaje sam kolnierz.
    const m = c.m; s.revolve(ring(7, 9, i.y1 - 4, i.y1 + 9), w(C.clad, g), { o: [d, 0, 0], n: 24 }); s.revolve(ring(9, 12, i.y1 + 6, i.y1 + 9), w(C.steel, g), { o: [d, 0, 0], n: 24 }); s.cyl([d, i.y1 - 3, 0], [d, i.y1 - 1, 0], 7, w(C.black, g), { n: 20 });
    while (c.drives.length % 4) c.drive(() => 0); m.aim(0, 0, 5, c.drive(() => 0)); c.drive(() => 0); c.drive(S => S[i.at + 5] > 2.5 ? 0 : 1); m.cyl([d, i.y1 + 9, 0], [d, i.y1 + 11, 0], 9.5, w(C.copper, g), { n: 20 });
    c.led([i.x0 + L * 0.5, i.y1 + 6, R * 0.35], i.at + 5);
    c.water({ shape: 2, x: i.cx, y0: i.y0 + T, y1: i.y1 - T, R: i.hw - T, D: R - T, r: r - T, at: i.at, group: g });
    i.disk = [d, i.y1 + 12, 0]; i.dysza = [x, y, b - a]; i.deep = R;
  },
  pressurizer(c, i) {
    const s = c.s, g = G.gear, R = i.hw, T = 9, H = i.y1 - i.y0, o = [i.cx, i.y0, 0];
    shell(s, half(R, 0, H, i.r, 8), half(R - T, T, H - T, i.r - T, 8), w(C.vessel, g), w(C.inside, g), { o, n: 40, step: 24 });
    for (const y of [0.33, 0.66]) s.revolve(ring(R - 1, R + 3, H * y, H * y + 5), w(C.steel, g), { o, n: 40 });
    // Grzalki od spodu.
    for (let k = 0; k < 12; k++) { const a = TAU * k / 12, r = R * 0.45, x = i.cx + r * Math.cos(a), z = r * Math.sin(a); s.cyl([x, i.y0 - 6, z], [x, i.y0 + H * 0.3, z], 2, w(C.copper, g), { n: 6 }); }
    s.cyl([i.cx, i.y1 - 8, 0], [i.cx, i.y1 - 30, 0], 3, w(C.clad, g), { n: 8 }); s.cyl([i.cx, i.y1 - 30, 0], [i.cx, i.y1 - 36, 0], 3, w(C.clad, g), { n: 10, r1: 9 });
    for (const q of i.sockets) if (q.pipe) nozzle(c, q, g, 7);
    collar(c, i, 26);
    c.water({ shape: 0, x: i.cx, y0: i.y0 + T, y1: i.y1 - T, R: R - T, r: i.r - T, at: i.at, group: g });
  },
  boiler(c, i) {
    const s = c.s, g = G.gear, R = i.hw, T = 9, H = i.y1 - i.y0, o = [i.cx, i.y0, 0];
    shell(s, half(R, 0, H, i.r, 9), half(R - T, T, H - T, i.r - T, 9), w(C.vessel, g), w(C.inside, g), { o, n: 56, step: 26 });
    for (const y of [0.22, 0.52, 0.74]) s.revolve(ring(R - 1, R + 4, H * y, H * y + 6), w(C.steel, g), { o, n: 56 });
    const legs = i.ducts.filter(d => d.pts.length > 2);
    if (legs.length) {
      // Sciana sitowa i przegroda komory wodnej.
      const y = Math.min(...legs.map(d => Math.min(...d.pts.map(p => p[1])))), r = R - T;
      s.revolve(ring(0, r + 2, y - 6, y + 3), w(C.steel, g), { o: [i.cx, 0, 0], n: 48 });
      s.box([i.cx - 2, i.y0 + 8, -r * 0.92], [i.cx + 2, y - 4, r * 0.92], w(C.steel, g));
      // Pek rurek w ksztalcie U: w kazdej warstwie te same trzy luki, wezsze przy scianie.
      const top = Math.max(...legs.map(d => Math.max(...d.pts.map(p => p[1])))), dz = 13;
      for (let z = -dz; z > -(r - 6); z -= dz) for (const zz of [z, -z]) {
        const wide = Math.sqrt(Math.max(0, (r - 5) ** 2 - z * z));
        for (let a = 8.5; a < wide; a += 11.5) {
          const yt = top - (r - 14 - a) * 0.95;
          s.tube(path([[i.cx - a, y, zz], [i.cx - a, yt, zz], [i.cx + a, yt, zz], [i.cx + a, y, zz]], 6, { arc: Math.min(a, 16), step: 400, arcs: 4 }), 2.7, w(C.tube, g), { n: 6 });
        }
      }
      for (const k of [0.3, 0.62]) { const yb = y + (top - y) * k; s.revolve(ring(r - 6, r - 1, yb - 1.5, yb + 1.5), w(C.steel, g), { o: [i.cx, 0, 0], n: 48 }); }
      // Osuszacze pary nad pekiem.
      const ys = top + 24;
      s.revolve(ring(0, r + 1, ys - 2, ys + 2), w(C.steel, g), { o: [i.cx, 0, 0], n: 48 });
      for (let a = -2; a <= 2; a++) for (let b = -2; b <= 2; b++) if (Math.hypot(a, b) < 2.4) s.cyl([i.cx + a * 18, ys, b * 18 - 9], [i.cx + a * 18, ys + 30, b * 18 - 9], 6.5, w(C.dryer, g), { n: 12, r1: 5 });
    }
    for (const q of i.sockets) if (q.pipe) nozzle(c, q, g, 10);
    collar(c, i, 40);
    c.water({ shape: 0, x: i.cx, y0: i.y0 + T, y1: i.y1 - T, R: R - T, r: i.r - T, at: i.at, group: g });
  },

  // ---- Maszynownia ---------------------------------------------------------------------------------------------
  turbine(c, i) {
    casing(c, i, { R: i.hh, nose: 0.42, N: 8, hub: 12, fat: 3, blades: 26, body: C.machine, legs: [0.14, 0.86] });
    for (const q of i.sockets) if (q.pipe && q.dir[1] === 0) nozzle(c, q, G.gear, 9, 4);
  },
  /** Drugi stopien na tym samym wale: krotki szeroki kadlub z dlugimi lopatkami, a pod nim osuszacz, w ktorym para gubi krople wody. */
  low_turbine(c, i) {
    const s = c.s, g = G.gear, y = i.axle, K = i.inner.casing, R = (K.y1 - K.y0) / 2, L = i.x1 - i.x0, f = i.flip ? -1 : 1, x = t => f > 0 ? i.x0 + L * t : i.x1 - L * t;
    casing(c, i, { R, nose: 0.62, N: 5, hub: 15, fat: 4.2, blades: 24, body: C.low, legs: [0.93] });
    // Klapy bezpieczenstwa na grzbiecie: pekaja, gdyby w skraplaczu uroslo cisnienie.
    for (const t of [0.55, 0.83]) { const h = y + R * (0.62 + 0.38 * t), r = Math.min(13, L * 0.1); s.cyl([x(t), h - 8, 0], [x(t), h + 8, 0], r + 3, w(C.low, g), { n: 24 }); s.cyl([x(t), h + 8, 0], [x(t), h + 11, 0], r + 5.5, w(C.navy, g), { n: 24 }); s.cyl([x(t), h + 11, 0], [x(t), h + 12.6, 0], r, w(C.orange, g), { n: 24 }); }
    // Osuszacz: beben w poprzek walu.
    const d = i.inner.drum, T = i.inner.skin, D = R + 14, wide = d.x1 - d.x0, tall = d.y1 - d.y0, cx = (d.x0 + d.x1) / 2, cy = (d.y0 + d.y1) / 2, r = Math.min(wide, tall) / 2 - 0.5, base = c.under(cx, d.y0);
    const loop = (e, q) => { const p = [], a = wide / 2 - e - q, b = tall / 2 - e - q; for (const [u, v, k] of [[1, 1, 0], [-1, 1, 1], [-1, -1, 2], [1, -1, 3]]) for (let j = 0; j <= 6; j++) { const z = Math.PI / 2 * (k + j / 6); p.push([cx + u * a + q * Math.cos(z), cy + v * b + q * Math.sin(z)]); } return p; };
    s.sleeve(loop(0, r), loop(T, r - T), -D, D, w(C.clad, g), w(C.inside, g), 34);
    for (const e of [-1, 1]) {
      s.prism(loop(-4, r + 4), e * D, e * (D + 5), w(C.navy, g)); s.prism(loop(5, r - 5), e * (D + 5), e * (D + 8.5), w(C.clad, g));
      loop(-0.8, r + 0.8).forEach((p, k) => { if (k % 2) s.cyl([p[0], p[1], e * (D + 5)], [p[0], p[1], e * (D + 8)], 1.7, w(C.shaft, g), { n: 6 }); });
      s.prism(loop(-1.6, r + 1.6), e * D * 0.42 - 2.5, e * D * 0.42 + 2.5, w(C.steel, g)); if (d.y0 - base > 2) s.box([cx - wide * 0.36, base, e * D * 0.7 - 6], [cx + wide * 0.36, d.y0 + 5, e * D * 0.7 + 6], e > 0 ? w(C.concrete, g) : C.concrete);
    }
    // Blachy zygzakiem: para skreca, a krople nie nadazaja i zostaja na nich.
    const h = u => tall / 2 - T - r + T + Math.sqrt(Math.max(0, (r - T) ** 2 - Math.max(0, Math.abs(u) - (wide / 2 - r)) ** 2)), n = Math.max(4, Math.round((wide - 2 * T) / 7)), low = i.inner.sump + 4;
    for (let k = 0; k < n; k++) {
      const u = (wide / 2 - T) * ((2 * k + 1) / n - 1) * 0.94, X = cx + u, up = cy + h(Math.abs(u) + 3) - 1.5; if (up - low < 9) continue;
      const p = [0, 1, 2, 3].map(q => [X + (q % 2 ? 2.4 : -2.4), low + (up - low) * q / 3]); s.prism([...p.map(q => [q[0] - 0.7, q[1]]), ...p.reverse().map(q => [q[0] + 0.7, q[1]])], -D + 3, D - 3, w(C.plain, g));
    }
    // Szyja, ktora sucha para idzie na lopatki.
    const cross = c.M.pipes.find(p => p.ends.some(e => e[0] === i.id && e[1] === 0)), top = y - R * 0.3, way = path([[cx, d.y1 - T - 1, 0], [cx, top, 0]], 18, { step: 40 });
    s.tube(way, 11.6, w(C.clad, g), { n: 20 }); s.cyl([cx, d.y1 - 1, 0], [cx, d.y1 + 4, 0], 16, w(C.steel, g), { n: 24 });
    if (cross) c.ribbons.push({ way, half: 9, at: cross.at, len: cross.len, group: g, order: 20 });
    c.water({ shape: 1, x: cx, y0: d.y0 + T, y1: d.y1 - T, R: wide / 2 - T, D, r: r - T, at: i.at, group: g });
    // Szklo wodowskazu na czole i odplyw wody pod bebnem.
    s.box([cx - 2.2, d.y0 + T, D + 8.5], [cx + 2.2, d.y1 - T, D + 11], w(C.glass, g)); if (d.y0 - base > 16) s.cyl([cx, base, -D * 0.2], [cx, d.y0 + 2, -D * 0.2], 4, w(C.feed, g), { n: 12 });
    for (const q of i.sockets) if (q.pipe) nozzle(c, q, g, 5, q.dir[1] ? i.inner.casing.y0 - q.at[1] + 14 : 3);
    i.deep = D;
  },
  generator(c, i) {
    const s = c.s, m = c.m, g = G.gear, y = i.cy, R = i.hh, o = [0, y, 0], T = 6, a = i.x0, b = i.x1, right = c.gap(i, 1) > 100, X = v => right ? v : a + b - v;
    shell(s, [[11, a], [R, a], [R, b], [11, b]], [[11, a + T], [R - T, a + T], [R - T, b - T], [11, b - T]], w(C.navy, g), w(C.navy, g), { o, n: 56, axis: 'x', step: 30 });
    for (const t of [0, 0.25, 0.5, 0.75, 1]) { const X = a + 4 + (b - a - 8) * t; s.revolve(ring(R - 2, R + 3.5, X - 2.5, X + 2.5), w(C.navy, g), { o, n: 56, axis: 'x' }); }
    // Uzwojenie stojana, zelazo i wirnik.
    s.revolve(ring(21, R - T - 1, a + 20, b - 20), w(paint(0x596066, { rough: 0.5, metal: 0.6, tex: TEX.smooth }), g), { o, n: 48, axis: 'x' });
    for (let k = 0; k < 24; k++) { const q = TAU * k / 24, r = 23.5; s.bar([a + 10, y + r * Math.cos(q), r * Math.sin(q)], [b - 10, y + r * Math.cos(q), r * Math.sin(q)], 4.2, w(C.copper, g)); }
    for (const X of [a + 13, b - 13]) s.revolve(ring(20, 28, X - 4, X + 4), w(C.copper, g), { o, n: 40, axis: 'x' });
    m.aim(0, y, 0, c.shaft);
    m.cyl([a - 34, y, 0], [b + 34, y, 0], 7, C.shaft, { n: 20 });
    m.cyl([a + 17, y, 0], [b - 17, y, 0], 16, C.shaft, { n: 32 });
    for (let k = 0; k < 10; k++) { const q = TAU * k / 10; m.bar([a + 19, y + 16 * Math.cos(q), 16 * Math.sin(q)], [b - 19, y + 16 * Math.cos(q), 16 * Math.sin(q)], 3.4, C.copper); }
    for (const X of [a + 17, b - 17]) m.cyl([X - 5, y, 0], [X + 5, y, 0], 17.4, C.steel, { n: 32 });
    // Wzbudnica z tarcza, ktora widac z daleka: po niej poznaje sie, ze wal sie kreci.
    m.cyl([X(b + 26), y, 0], [X(b + 34), y, 0], 15, C.copper, { n: 24 });
    for (let k = 0; k < 3; k++) { const q = TAU * k / 3; m.bar([X(b + 34.6), y, 0], [X(b + 34.6), y + 13 * Math.cos(q), 13 * Math.sin(q)], 4, C.black); }
    if (c.gap(i, right ? -1 : 1) > 37) m.cyl([X(a - 20), y, 0], [X(a - 12), y, 0], 12, C.navy, { n: 24 });
    s.box([X(b + 8), y - 30, -16], [X(b + 22), y + 10, 16], C.navy, { bevel: 3 });
    // Wyprowadzenie mocy: trzy oslony szyn w gore i do transformatora za hala.
    c.busbars?.(i, y + R - 4);
    c.bed(a - 8, b + 30, 46, y - R - 4, i, right);
  },
  condenser(c, i) {
    const s = c.s, g = G.gear, D = c.deep(i), T = 9, f = w(C.vessel, g), k = w(C.inside, g);
    s.crate([i.x0, i.y0, -D], [i.x1, i.y1, D], T, f, { step: 34 });
    // Zebra kadluba.
    for (let x = i.x0 + 34; x < i.x1 - 40; x += 38) for (const z of [-D - 3, D + 3]) s.box([x - 2, i.y0 + 4, z - 3], [x + 2, i.y1 - 4, z + 3], f);
    for (const t of [0.33, 0.66]) { const y = i.y0 + (i.y1 - i.y0) * t; for (const z of [-D - 2.5, D + 2.5]) s.box([i.x0 + 6, y - 2, z - 2.5], [i.x1 - 6, y + 2, z + 2.5], f); }
    bundle(c, i, D - T - 5, g, k);
    for (const q of i.sockets) if (q.pipe) nozzle(c, q, g, 8);
    c.water({ shape: 1, x: i.cx, y0: i.y0 + T, y1: i.y1 - T, R: i.hw - T, D: D - T, r: 0, at: i.at, group: g, inset: room(i) });
    if (c.M.hull) c.rest(i, D); else plinth(c, i, D);
  },
  exchanger(c, i) { PARTS.condenser(c, i); },
  tower(c, i) {
    const s = c.s, g = G.gear, W = i.hw, H = i.y1 - i.y0, base = i.y0, L = 0.16 * H, o = [i.cx, base, 0];
    const R = v => { const z = (v - 0.32) / 0.68; return (W - 8) * (0.62 + 0.38 * z * z); };
    const wall = (d, up) => { const p = []; for (let k = 0; k <= 26; k++) { const v = 0.84 * (up ? 1 - k / 26 : k / 26); p.push([R(v) - d(v), H * (1 - v)]); } return p; };
    const out = wall(() => 0, true), into = wall(v => 6 + 5 * (v / 0.84) ** 3, true);
    shell(s, out, into, w(C.dome, g), w(c.zgodna ? C.concrete : C.dark, g), { o, n: 96, step: 30 });
    s.revolve(ring(R(0) - 7, R(0) + 6, H - 9, H + 1), w(C.concrete, g), { o, n: 96 });
    const stripe = [C.red, C.white];
    for (let k = 0; k < 4; k++) { const v = 0.035 + 0.035 * k, r = R(v) + 0.7; s.revolve([[r, H * (1 - v) - 15], [r, H * (1 - v)], [r - 3, H * (1 - v)], [r - 3, H * (1 - v) - 15]], w(paint(k % 2 ? 0xe6e2d8 : 0xb23524, { rough: 0.8, tex: TEX.concrete }), g), { o, n: 96 }); }
    // Skosne slupy, przez ktore wchodzi powietrze.
    const r1 = R(0.84) - 5, y1 = L + 2, n = 26, rb = W - 13;
    for (let k = 0; k < n; k++) for (const e of [-0.5, 0.5]) {
      const a = TAU * k / n, b = TAU * (k + e) / n;
      s.cyl([i.cx + rb * Math.cos(a), base + 6, rb * Math.sin(a)], [i.cx + r1 * Math.cos(b), base + y1, r1 * Math.sin(b)], 3.4, w(C.concrete, g), { n: 7 });
    }
    // Basen pod spodem.
    const hb = 0.16 * H * 0.42 + 8;
    s.revolve([[0, 0], [W, 0], [W, hb], [W - 9, hb], [W - 9, 9], [0, 9]], w(C.concrete, g), { o, n: 96, step: 40 });
    footing(c, i);
    // Zraszacze i wypelnienie, po ktorym splywa woda.
    const ys = (i.sockets[0] ? i.sockets[0].at[1] : base + H * 0.55) - base, v = 1 - ys / H, rs = R(Math.min(v, 0.84)) - 12;
    s.osobno('zraszacz', () => {
    s.cyl([i.cx, base + hb, 0], [i.cx, base + ys + 6, 0], 9, w(C.concrete, g), { n: 20 });
    for (let k = 0; k < 16; k++) { const a = TAU * k / 16; s.cyl([i.cx, base + ys, 0], [i.cx + rs * Math.cos(a), base + ys, rs * Math.sin(a)], 3.6, w(C.clad, g), { n: 8 }); }
    for (const t of [0.42, 0.72, 0.97]) s.revolve(ring(rs * t - 1.6, rs * t + 1.6, ys - 5, ys - 1.8), w(C.clad, g), { o, n: 56 });
    });
    if (!c.zgodna) for (let k = 0; k < 3; k++) { const yk = L + 24 + k * 15, rk = R(1 - yk / H) - 11; s.revolve(ring(10, rk, yk, yk + 9), w(paint(0x9c8f78, { rough: 0.95, tex: TEX.siding, scale: 1.7 }), g), { o, n: 64, step: 40 }); }
    c.drops = { x: i.cx, y0: base + L * 0.7, y1: base + ys - 6, R: v => R(1 - (v - base) / H) - 14, at: i.at };
    c.plume = { x: i.cx, y: base + H, R: R(0) - 10 };
    // Drabina, swiatla na koronie i pomost.
    const a = 0.7; for (let k = 0; k < 24; k++) { const v0 = 0.84 * k / 24, v1 = 0.84 * (k + 1) / 24; for (const d of [-0.028, 0.028]) s.bar([i.cx + (R(v0) + 5) * Math.cos(a + d), base + H * (1 - v0), (R(v0) + 5) * Math.sin(a + d)], [i.cx + (R(v1) + 5) * Math.cos(a + d), base + H * (1 - v1), (R(v1) + 5) * Math.sin(a + d)], 1.8, w(C.rail, g)); }
    for (let k = 0; k < 6; k++) { const q = TAU * (k + 0.5) / 6; s.ball([i.cx + (R(0) + 2) * Math.cos(q), base + H + 4, (R(0) + 2) * Math.sin(q)], 3.4, w(paint(0xff4030, { glow: 0.8 }), g), { n: 8 }); }
    i.sockets.forEach((q, k) => { const f = () => nozzle(c, q, g, 6, 14); if (q.pipe) if (k) f(); else s.osobno('zraszacz', f); });
    c.water({ shape: c.zgodna ? 0.25 : 0, x: i.cx, y0: base + 9, y1: base + hb - 2, R: W - 9, r: 0, at: i.at, group: g });
  },

  // ---- Pompy, zawory i zasilanie -------------------------------------------------------------------------------
  pump(c, i) {
    const s = c.s, m = c.m, g = G.gear, R = Math.min(i.hw, i.hh) - 2, o = [i.cx, i.cy, 0], D = 13;
    shell(s, [[5, -D], [R, -D], [R, D], [5, D]], [[5, -D + 4], [R - 4.5, -D + 4], [R - 4.5, D - 4], [5, D - 4]], w(C.vessel, g), w(C.inside, g), { o, n: 40, axis: 'z' });
    for (const z of [-D + 2, D - 2]) s.revolve(ring(R - 1, R + 4, z - 2, z + 2), w(C.vessel, g), { o, n: 40, axis: 'z' });
    bolts(s, o, 'z', R + 1.5, D, 14, w(C.shaft, g), 1.5, 2.5);
    // Wirnik.
    m.aim(i.cx, i.cy, 1, c.drive((S, dt, was) => (was + S[i.at + 4] * dt * 8.5 * (i.flip ? -1 : 1)) % TAU));
    m.cyl([i.cx, i.cy, -D - 26], [i.cx, i.cy, 7], 4, C.shaft, { n: 12 });
    m.revolve(ring(3, R - 7, -6, -3.5), C.blade, { o, n: 36, axis: 'z' });
    m.ball([i.cx, i.cy, 6], 5.5, C.shaft, { n: 12 });
    for (let k = 0; k < 7; k++) {
      const a = TAU * k / 7; let p = null;
      for (let q = 0; q <= 4; q++) { const r = 4 + (R - 12) * q / 4, b = a + 0.95 * q / 4, e = [i.cx + r * Math.cos(b), i.cy + r * Math.sin(b), 1]; if (p) m.bar(p, e, 9, q % 2 ? C.blade : C.blade, 2.2); p = e; }
    }
    // Silnik z zebrami za korpusem.
    const z0 = -D - 12, z1 = z0 - 48, r = R * 0.78;
    s.cyl([i.cx, i.cy, -D], [i.cx, i.cy, z0], r * 0.62, C.steel, { n: 20 });
    s.cyl([i.cx, i.cy, z0], [i.cx, i.cy, z1], r - 2.5, C.motor, { n: 24 });
    for (let k = 0; k < 20; k++) { const a = TAU * k / 20; s.bar([i.cx + r * Math.cos(a), i.cy + r * Math.sin(a), z0 - 5], [i.cx + r * Math.cos(a), i.cy + r * Math.sin(a), z1 + 6], 2, C.motor); }
    for (const z of [z0, z1 + 4]) s.revolve(ring(4, r + 1, z - 4, z), C.motor, { o, n: 28, axis: 'z' });
    s.box([i.cx - 8, i.cy + r - 3, z1 + 14], [i.cx + 8, i.cy + r + 7, z1 + 34], C.motor, { bevel: 2 });
    c.led([i.cx, i.cy + r + 10, z1 + 24], i.at + 5);
    // Stopa.
    const base = c.under(i.cx, i.y0), top = i.y0 - 1;
    s.box([i.cx - 19, top - 5, z1], [i.cx + 19, top, D + 2], C.frame);
    for (const z of [z0 - 8, z1 + 8, -2]) s.box([i.cx - 14, top, z - 4], [i.cx + 14, i.cy - r * 0.6, z + 4], z > -10 ? w(C.frame, g) : C.frame);
    if (!stone(c, i, z1, D + 2, top - 5)) pier(c, i.cx - 19, i.cx + 19, z1, D + 2, top - 5, base);
    for (const q of i.sockets) flange(c, q, g);
  },
  valve(c, i) { fitting(c, i, false); },
  relief(c, i) { fitting(c, i, true); },
  injection(c, i) {
    const s = c.s, g = G.gear, R = i.hw, H = i.y1 - i.y0, o = [i.cx, i.y0, 0], T = 7;
    const out = [[0, 0], [R, 0], [R, H - 10], [R * 0.6, H - 2], [0, H + 2]], into = [[0, T], [R - T, T], [R - T, H - 14], [R * 0.58, H - 8], [0, H - 4]];
    shell(s, out, into, w(C.white.k ? paint(0xd7dcd8, { rough: 0.5, metal: 0.1, tex: TEX.steel }) : C.white, g), w(C.inside, g), { o, n: 48, step: 30 });
    // Obrecze i drabina znikaja razem ze zbiornikiem, do ktorego sa przykrecone.
    s.with({ whole: true, edge: 3 - R }, () => { for (const y of [0.12, 0.5, 0.86]) s.revolve(ring(R - 1, R + 2.5, H * y, H * y + 4), w(C.navy, g), { o, n: 48 }); s.one(() => ladder(c, i.cx, -R - 4, i.y0, i.y1 + 6)); });
    s.cyl([i.cx + R * 0.4, i.y1 - 8, -R * 0.3], [i.cx + R * 0.4, i.y1 + 8, -R * 0.3], 4, w(C.clad, g), { n: 10 });
    for (const q of i.sockets) if (q.pipe) nozzle(c, q, g, 7);
    c.water({ shape: 0, x: i.cx, y0: i.y0 + T, y1: i.y1 - 14, R: R - T, r: 0, at: i.at, group: g });
    const base = c.under(i.cx, i.y0);
    if (i.y0 - base > 4) { s.box([i.x0 - 6, i.y0 - 6, -R - 6], [i.x1 + 6, i.y0, R + 6], C.frame); stand(c, i.x0 + 4, i.x1 - 4, -R + 4, R - 4, i.y0 - 6, base); }
  },
  accumulator(c, i) { PARTS.injection(c, i); c.led([i.cx, i.y1 + 8, 0], i.at + 5); },
  diesel(c, i) {
    genset(c, i, 0, 0); for (const q of c.sets) if (q.id === i.id) genset(c, i, ...q.move);
  },
  battery(c, i) {
    const s = c.s, W = i.x1 - i.x0, h = i.y1 - i.y0, n = Math.max(3, Math.round(W / 22));
    for (const z of [-20, 4]) { s.box([i.x0, i.y0, z], [i.x1, i.y0 + 5, z + 18], C.frame); for (let k = 0; k < n; k++) { const x = i.x0 + W * k / n; s.box([x + 1.5, i.y0 + 5, z + 1], [x + W / n - 1.5, i.y0 + h * 0.8, z + 17], C.navy, { bevel: 1.5 }); for (const e of [0.3, 0.7]) s.cyl([x + W / n * e, i.y0 + h * 0.8, z + 9], [x + W / n * e, i.y0 + h * 0.88, z + 9], 2, e < 0.5 ? C.red : C.black, { n: 8 }); } }
    c.led([i.cx, i.y1, -2], i.at + 5);
    const base = c.under(i.cx, i.y0); if (i.y0 - base > 3) pier(c, i.x0, i.x1, -20, 22, i.y0, base);
  },
  filter(c, i) {
    const s = c.s, h = i.y1 - i.y0, R = Math.min(i.hw * 0.8, 34);
    s.revolve(half(R, 0, h * 0.86, R * 0.7, 8), C.clad, { o: [i.cx, i.y0, 0], n: 36 });
    s.cyl([i.cx, i.y0 + h * 0.8, 0], [i.cx, i.y1 + 60, 0], 7, C.clad, { n: 14 });
    c.led([i.cx + R, i.y0 + h * 0.5, 0], i.at + 5); c.vent = [i.cx, i.y1 + 64, 0];
    const base = c.under(i.cx, i.y0); if (i.y0 - base > 3) pier(c, i.cx - R, i.cx + R, -R, R, i.y0, base);
  },
  joint(c, i) {
    const R = 11; c.s.ball([i.cx, i.cy, 0], R + 3, w(C.clad, G.pipes), { n: 18 });
    for (const q of i.sockets) if (q.pipe) flange(c, q, G.pipes);
  },
  wall(c, i) {
    const d = c.wallDeep?.(i) ?? 110, k = w(C.concrete, G.walls);
    c.s.box([i.x0, i.y0, -d], [i.x1, i.y1, d], k, { step: 40 });
  },
  sea(c, i) {
    const D = 60, T = 7;
    c.s.crate([i.x0, i.y0, -D], [i.x1, i.y1, D], T, w(C.vessel, G.gear), { step: 30 });
    for (let k = 0; k < 9; k++) { const x = i.x0 + 12 + (i.x1 - i.x0 - 24) * k / 8; c.s.box([x - 1.5, i.y0 - 3, -D + 6], [x + 1.5, i.y0, D - 6], C.black); }
    for (const q of i.sockets) if (q.pipe) nozzle(c, q, G.gear, 6);
    c.water({ shape: 1, x: i.cx, y0: i.y0 + T, y1: i.y1 - T, R: i.hw - T, D: D - T, r: 0, at: i.at, group: G.gear });
  },

  // ---- Baseny i hala paliwa --------------------------------------------------------------------------------------
  pool(c, i) {
    const s = c.s, g = G.vessel, D = Math.max(90, i.hw * 0.95), T = 16;
    s.crate([i.x0, i.y0, -D], [i.x1, i.y1, D], T, w(C.concrete, g), { without: ['+y'], step: 40 });
    // Kafle nie dotykaja betonu: wspolna plaszczyzna migotalaby na czole ciecia.
    const o = 0.5, [a, b] = [i.x0 + T + o, i.x1 - T - o], q = 2.5, top = i.y1 - 4, k = w(C.tile, g), y = i.y0 + T + o, d = D - T - o;
    s.box([a, y, -d], [a + q, top, d], k, { step: 40 }); s.box([b - q, y, -d], [b, top, d], k, { step: 40 });
    s.box([a, y, -d], [b, y + q, d], k, { step: 40 }); s.box([a, y, -d], [b, top, -d + q], k, { step: 40 });
    s.box([a, y, d - q], [b, top, d], k, { step: 40 });
    rail(c, i.y1, [[i.x0 + 5, D - 5], [i.x0 + 5, -D + 5], [i.x1 - 5, -D + 5], [i.x1 - 5, D - 5]], w(C.rail, g));
    // Pomost nad woda, na nim napedy pretow.
    const z = c.M.find('core')?.cx ?? i.cx;
    s.box([z - 26, i.y1 + 8, -D - 4], [z + 26, i.y1 + 13, D + 4], w(C.frame, g)); for (const e of [-1, 1]) s.box([z + e * 26 - 3, i.y1, -D - 4], [z + e * 26 + 3, i.y1 + 20, D + 4], w(C.yellow, g));
    for (const e of [-14, 0, 14]) { s.box([z + e - 5, i.y1 + 13, -14], [z + e + 5, i.y1 + 46, -4], w(C.navy, g), { bevel: 2 }); s.cyl([z + e, i.y1 + 13, -9], [z + e, (c.M.find('core')?.y1 ?? i.y0) + 4, -9], 1.8, w(C.shaft, g), { n: 6 }); }
    for (const p of i.sockets) if (p.pipe) nozzle(c, p, g, 7);
    c.water({ shape: 1, x: i.cx, y0: i.y0 + T + q, y1: i.y1 - 2, R: i.hw - T - q, D: D - T - q, r: 0, at: i.at, group: g, glow: 1 });
  },
  store(c, i) {
    const s = c.s, g = G.vessel, D = 105, T = 16;
    s.crate([i.x0, i.y0, -D], [i.x1, i.y1, D], T, w(C.concrete, g), { without: ['+y'], step: 40, bottom: w(C.dark, g) });
    const n = Math.floor((i.x1 - i.x0 - 2 * T - 12) / 22), dx = (i.x1 - i.x0 - 2 * T - 12) / n;
    for (let a = 0; a < n; a++) for (let z = -D + T + 14; z < D - T - 10; z += 22) {
      const x = i.x0 + T + 6 + dx * (a + 0.5), y = i.y0 + T;
      s.box([x - dx * 0.42, y, z - 9], [x + dx * 0.42, y + 78, z + 9], w((a * 5 + z) % 3 < 1.2 ? C.steel : C.inside, g));
    }
    rail(c, i.y1, [[i.x0 + 5, D - 5], [i.x0 + 5, -D + 5], [i.x1 - 5, -D + 5], [i.x1 - 5, D - 5]], w(C.rail, g));
    c.water({ shape: 1, x: i.cx, y0: i.y0 + T, y1: i.y1 - 2, R: i.hw - T, D: D - T, r: 0, at: i.at, group: g });
    const base = c.under(i.cx, i.y0); if (i.y0 - base > 3) for (let x = i.x0 + 20; x < i.x1; x += 90) for (const z of [-D + 14, D - 14]) s.box([x - 9, base, z - 9], [x + 9, i.y0, z + 9], z > 0 ? w(C.concrete, g) : C.concrete);
  },
  crane(c, i) {
    // Szyny leza na wspornikach przy scianach budynku i w tej samej szerokosci ida dalej na dwor.
    const s = c.s, inn = c.houses.filter(h => h.x0 < i.x1 - 20 && h.x1 > i.x0 + 20), D = i.reach = inn.length ? Math.min(...inn.map(h => h.D)) - c.T - 14 : 128, y = i.y0;
    for (const h of inn) { const n = Math.max(1, Math.round((h.x1 - h.x0) / 92)), gap = h.D - c.T; if (gap - D < 30) for (let k = 0; k <= n; k++) { const x = Math.min(h.x1 - c.T - 5, Math.max(h.x0 + c.T + 5, h.x0 + (h.x1 - h.x0) * k / n)); if (x > i.x0 && x < i.x1 && !(h.dome && Math.hypot(x - h.dome.cx, D) < h.dome.hw + 16)) for (const e of [-1, 1]) s.box([x - 5, y - 20, e > 0 ? D - 6 : -gap], [x + 5, y - 10.1, e > 0 ? gap : 6 - D], e > 0 ? w(C.frame, G.walls) : C.frame); } }
    for (const z of [-D, D]) { s.box([i.x0, y - 10, z - 6], [i.x1, y, z + 6], z > 0 ? w(C.frame, G.walls) : C.frame); s.box([i.x0, y, z - 2], [i.x1, y + 4, z + 2], z > 0 ? w(C.steel, G.walls) : C.steel); }
    const x = i.x0 + (i.x1 - i.x0) * 0.62;
    for (const e of [-20, 20]) s.box([x + e - 5, y + 4, -D - 6], [x + e + 5, y + 24, D + 6], C.yellow);
    s.box([x - 24, y + 24, -34], [x + 24, y + 40, 4], C.navy, { bevel: 3 });
    s.bar([x, y + 24, -14], [x, y - 60, -14], 3, C.black); s.box([x - 6, y - 74, -20], [x + 6, y - 60, -8], C.yellow);
    canopy(c, i, D);
  },
  supply(c, i) {
    const s = c.s, y = i.y0, z = 26;
    s.box([i.x0 - 10, y + 12, -z], [i.x1 + 10, y + 18, z], C.black);
    for (const x of [i.x0 + 4, i.x0 + 20, i.x1 - 4]) for (const e of [-1, 1]) s.cyl([x, y + 8, e * (z - 7)], [x, y + 8, e * z], 8, C.black, { n: 16 });
    for (let k = 0; k < 4; k++) s.box([i.x0 + 4 + k * 16, y + 18, -7], [i.x0 + 15 + k * 16, i.y1 - 8, 7], C.clad, { bevel: 1.5 });
    s.box([i.x0, y + 18, -20], [i.x1, y + 26, 20], C.yellow);
    s.box([i.x1 + 12, y + 8, -z + 2], [i.x1 + 40, y + 52, z - 2], C.red, { bevel: 4 }); s.box([i.x1 + 30, y + 30, -z + 5], [i.x1 + 41, y + 46, z - 5], C.glass);
  },
  yard(c, i) {
    const s = c.s, n = Math.max(1, Math.floor((i.x1 - i.x0) / 62)), h = i.y1 - i.y0;
    s.box([i.x0, i.y0, -86], [i.x1, i.y0 + 5, 40], C.concrete, { step: 60 });
    for (let k = 0; k < n; k++) for (const z of [-56, 8]) { const x = i.x0 + (i.x1 - i.x0) * (k + 0.5) / n; s.revolve([[0, 0], [24, 0], [24, h * 0.8], [20, h * 0.86], [0, h * 0.86]], C.white.k ? C.concrete : C.white, { o: [x, i.y0 + 5, z], n: 28 }); for (let q = 0; q < 4; q++) { const a = TAU * (q + 0.5) / 4; s.box([x + 23 * Math.cos(a) - 4, i.y0 + 10, z + 23 * Math.sin(a) - 4], [x + 23 * Math.cos(a) + 4, i.y0 + 18, z + 23 * Math.sin(a) + 4], C.black); } }
  },

  // ---- Statek kosmiczny ------------------------------------------------------------------------------------------
  tank(c, i) {
    const o = [0, i.cy, 0], R = i.hh, T = 10, g = G.vessel, L = i.x1 - i.x0;
    shell(c.s, half(R, i.x0, i.x1, i.r, 10), half(R - T, i.x0 + T, i.x1 - T, i.r - T, 10), w(paint(0xdfe3e4, { rough: 0.45, metal: 0.2, tex: TEX.steel }), g), w(C.cryo, g), { o, axis: 'x', n: 72, step: 34 });
    for (const t of [0.3, 0.5, 0.7]) c.s.revolve(ring(R - 1, R + 3, i.x0 + L * t - 3, i.x0 + L * t + 3), w(C.steel, g), { o, axis: 'x', n: 64 });
    for (const q of i.sockets) if (q.pipe) nozzle(c, q, g, 7);
    c.water({ shape: 2, x: i.cx, y0: i.y0 + T, y1: i.y1 - T, R: i.hw - T, D: R - T, r: i.r - T, at: i.at, group: g });
  },
  /** Podgrzewacz wody: lezacy plaszcz z para z upustu, komory z woda zasilajaca na obu koncach i proste rurki miedzy nimi. */
  heater(c, i) {
    if (!i.ducts.length || Math.abs(i.sockets[0].dir[0]) < 0.5) return PARTS.other(c, i);
    const s = c.s, g = G.gear, R = i.hh, T = 8, r = Math.min(R * 0.5, 16), o = [0, i.cy, 0], [a, b] = room(i).map((v, k) => k ? v - 1.5 : v + 1.5), L = b - a, head = w(C.motor, g), body = w(C.clad, g);
    const out = half(R, i.x0, i.x1, r, 7), into = half(R - T, i.x0 + T, i.x1 - T, r - T, 7), set = new Set(into);
    const k = out.findIndex((p, n) => n && p[1] - out[n - 1][1] > L * 0.5); if (k > 0) out.splice(k, 0, [R, a], [R, b]);
    s.revolve([...out, ...[...into].reverse()], body, { o, axis: 'x', n: 52, step: 30, paints: (n, p, q) => set.has(p) && set.has(q) ? w(C.inside, g) : (p[1] + q[1]) / 2 < a || (p[1] + q[1]) / 2 > b ? head : body });
    // Komory sa przykrecone, zeby dalo sie wyjac pek rurek.
    for (const x of [a, b]) { for (const e of [-3, 3]) s.revolve(ring(R - 1, R + 7, x + e - 2.4, x + e + 2.4), w(C.steel, g), { o, axis: 'x', n: 52 }); bolts(s, [0, i.cy, 0], 'x', R + 4, x - 8, 28, w(C.shaft, g), 1.6, 16); s.revolve(ring(0, R - T - 0.1, x - 2, x + 2), w(C.steel, g), { o, axis: 'x', n: 44 }); }
    for (const t of [0.3, 0.7]) s.revolve(ring(R - 1, R + 1.6, a + L * t - 2.5, a + L * t + 2.5), w(C.steel, g), { o, axis: 'x', n: 44 });
    const rows = i.ducts.filter(d => Math.abs(d.pts[0][0] - d.pts[1][0]) > L * 0.8), q = (rows[0]?.w ?? 5) / 2 + 1;
    for (const d of rows) for (let z = 13; z < R; z += 13) for (const e of [-1, 1]) if (Math.hypot(d.pts[0][1] - i.cy, z) < R - T - q - 2) s.cyl([a, d.pts[0][1], e * z], [b, d.pts[0][1], e * z], q, w(C.tube, g), { n: 8 });
    // Przegrody na przemian z gory i z dolu: para idzie zygzakiem przez pek.
    for (const [n, t] of [0.27, 0.5, 0.73].entries()) { const p = [], u = n % 2 ? -1 : 1, z = R - T - 1; for (let j = 0; j <= 20; j++) { const v = -0.35 + (Math.PI + 0.7) * j / 20; p.push([z * Math.cos(v), i.cy + u * z * Math.sin(v)]); } if (n % 2 === 0) s.prism(p, a + L * t - 0.9, a + L * t + 0.9, w(C.dark, g), { axis: 'x' }); }
    const steam = i.sockets[2]; if (steam) s.box([steam.at[0] - 15, i.y1 - T - 5, -15], [steam.at[0] + 15, i.y1 - T - 3, 15], w(C.steel, g));
    // Pompka zbiera skropliny z dna i dotlacza je do wody za podgrzewaczem.
    const end = i.sockets[i.forward ? 1 : 0], d = Math.sign(end.at[0] - i.cx), xs = (d > 0 ? b : a) - d * 14, xe = end.at[0] + d * 17, yl = i.y0 - 13;
    if (end.pipe) { s.tube(path([[xs, i.y0 + 3, 0], [xs, yl, 0], [xe, yl, 0], [xe, i.cy - end.pipe / 2, 0]], 6, { arcs: 4 }), 3, w(C.feed, g), { n: 10 }); const m = (xs + xe) / 2; s.cyl([m - 4, yl, 0], [m + 4, yl, 0], 8, w(C.navy, g), { n: 20 }); s.cyl([m, yl, -6], [m, yl, -26], 6, w(C.motor, g), { n: 16 }); }
    c.water({ shape: 2, x: i.cx, y0: i.y0 + T, y1: i.y1 - T, R: i.hw - T, D: R - T, r: r - T, at: i.at, group: g, inset: [a, b] });
    for (const p of i.sockets) if (p.pipe) nozzle(c, p, g, 7);
    c.rest(i, R); i.deep = R + 7;
  },
  /** Kazdy element, ktorego makieta jeszcze nie zna: lezacy albo stojacy plaszcz z peczkiem rurek w srodku i krocem przy kazdej rurze. */
  other(c, i) {
    const s = c.s, g = G.gear, lie = i.hw >= i.hh, R = Math.min(i.hw, i.hh, 88), T = Math.min(7, R * 0.2), axis = lie ? 'x' : 'y', o = lie ? [0, i.cy, 0] : [i.cx, 0, 0], a = lie ? i.x0 : i.y0, b = lie ? i.x1 : i.y1, L = b - a, r = Math.min(R * 0.62, L * 0.3);
    shell(s, half(R, a, b, r, 7), half(R - T, a + T, b - T, Math.max(r - T, 2), 7), w(C.clad, g), w(C.inside, g), { o, axis, n: 48, step: 30 });
    for (const t of [0.24, 0.76]) s.revolve(ring(R - 1, R + 2.5, a + L * t - 2.5, a + L * t + 2.5), w(C.navy, g), { o, axis, n: 44 });
    // Peczek rurek zawracajacych przy koncu, miedzy dnem sitowym a przegrodami.
    const at = (p, q, z) => lie ? [p, i.cy + q, z] : [i.cx + q, p, z], p0 = a + L * 0.18, p1 = b - L * 0.16, n = Math.max(1, Math.floor((R - T) * 0.78 / 9));
    s.revolve(ring(0, R - T, p0 - 2, p0 + 2), w(C.steel, g), { o, axis, n: 40 }); for (const t of [0.42, 0.68]) s.revolve(ring(0, (R - T) * 0.86, a + L * t - 0.9, a + L * t + 0.9), w(C.dark, g), { o, axis, n: 36 });
    for (let k = 1; k <= n; k++) for (const z of [-1.5, -13, -24]) if (Math.hypot(k * 9, z) < R - T - 4) s.tube(path([at(p0, k * 9, z), at(p1 - (n - k) * 2, k * 9, z), at(p1 - (n - k) * 2, -k * 9, z), at(p0, -k * 9, z)], 5, { arc: Math.min(k * 9, 14), step: 400, arcs: 4 }), 2.3, w(C.tube, g), { n: 6 });
    c.water(lie ? { shape: 2, x: i.cx, y0: i.cy - R + T, y1: i.cy + R - T, R: i.hw - T, D: R - T, r: Math.max(r - T, 2), at: i.at, group: g } : { shape: 0, x: i.cx, y0: i.y0 + T, y1: i.y1 - T, R: R - T, r: Math.max(r - T, 2), at: i.at, group: g });
    for (const q of i.sockets) if (q.pipe) nozzle(c, q, g, 7);
    c.rest(i, R); i.deep = R;
  },
  shield(c, i) { c.s.revolve([[0, i.x0], [i.hh, i.x0], [i.hh, i.x1], [0, i.x1]], w(C.lead, G.vessel), { o: [0, i.cy, 0], axis: 'x', n: 56, step: 30 }); },
  reflector(c, i) {
    const o = [0, i.cy, 0], R = i.hh, T = 8, g = G.vessel, core = c.M.find('core'), r = (core?.hh ?? R * 0.55) + 4;
    c.s.revolve(ring(R - T, R, i.x0, i.x1), w(C.vessel, g), { o, axis: 'x', n: 64, step: 30 });
    c.s.revolve(ring(r, r + 5, i.x0 + 6, i.x1 - 6), w(C.steel, g), { o, axis: 'x', n: 56, step: 30 });
    for (const X of [i.x0, i.x1 - T]) c.s.revolve(ring(X === i.x0 ? 0 : r * 0.92, R, X, X + T), w(C.vessel, g), { o, axis: 'x', n: 64 });
    const m = (r + R - T + 5) / 2, d = (R - T - r - 5) / 2 - 1.5;
    for (let k = 0; k < 12; k++) { const a = TAU * (k + 0.5) / 12, y = i.cy + m * Math.cos(a), z = m * Math.sin(a); c.s.cyl([i.x0 + 12, y, z], [i.x1 - 12, y, z], d, w(C.graphite, g), { n: 18 }); c.s.cyl([i.x0 - 10, y, z], [i.x0 + 1, y, z], d * 0.6, w(C.navy, g), { n: 12 }); }
    for (const q of i.sockets) if (q.pipe) nozzle(c, q, g, 7);
  },
  nozzle(c, i) {
    const g = G.gear, L = i.x1 - i.x0, R = i.hh, o = [0, i.cy, 0];
    const r = t => t < 0.18 ? R * (0.62 - 0.40 * Math.sin(t / 0.18 * Math.PI / 2)) : R * (0.22 + 0.74 * Math.sin((t - 0.18) / 0.82 * Math.PI / 2) ** 0.85);
    const p = d => Array.from({ length: 31 }, (_, k) => [r(k / 30) + d, i.x0 + L * k / 30]);
    shell(c.s, p(0), p(-7), w(C.copper, g), w(C.black, g), { o, axis: 'x', n: 72 });
    for (let k = 2; k < 12; k++) { const t = 0.12 + k * 0.073; c.s.revolve(ring(r(t) - 2, r(t) + 3, i.x0 + L * t - 2, i.x0 + L * t + 2), w(C.steel, g), { o, axis: 'x', n: 64 }); }
    c.flame = { x: i.x0 + L * 0.18, x1: i.x1, y: i.cy, r0: R * 0.2, r1: R * 0.93 };
  },
  turbopump(c, i) {
    const o = [0, i.cy, 0], g = G.gear, L = i.x1 - i.x0, x = t => i.x0 + L * t, R = i.hh * 0.86, s = c.s;
    shell(s, [[6, x(0)], [R, x(0.04)], [R, x(0.42)], [R * 0.5, x(0.5)], [R, x(0.58)], [R, x(0.96)], [6, x(1)]], [[6, x(0) + 5], [R - 5, x(0.06)], [R - 5, x(0.4)], [R * 0.5 - 5, x(0.5)], [R - 5, x(0.6)], [R - 5, x(0.94)], [6, x(1) - 5]], w(C.vessel, g), w(C.inside, g), { o, axis: 'x', n: 48 });
    c.m.aim(0, i.cy, 0, c.drive((S, dt, was) => (was + S[i.at + 4] * dt * 14) % TAU));
    c.m.cyl([i.x0 - 6, i.cy, 0], [i.x1 + 6, i.cy, 0], 4, C.shaft, { n: 14 });
    for (const [t, n] of [[0.18, 9], [0.3, 9], [0.7, 24], [0.82, 24]]) for (let k = 0; k < n; k++) blade(c.m, x(t), i.cy, TAU * k / n, 5, R - 7, 3.5, 0.6, C.blade);
    for (const q of i.sockets) flange(c, q, g);
  },
};

// ---- Wspolne kawalki -------------------------------------------------------------------------------------------

/** Kadlub turbiny z lopatkami, kawalek wspolnego walu, lozyska i cokol. `nose` to wezszy koniec wzgledem szerszego, `N` liczba stopni. */
function casing(c, i, { R, nose, N, hub, fat, blades, body, legs }) {
  const s = c.s, m = c.m, g = G.gear, T = 8, y = i.axle, r0 = R * nose, rs = 9, L = i.x1 - i.x0, f = i.flip ? -1 : 1;
  const x = t => f > 0 ? i.x0 + L * t : i.x1 - L * t, rr = t => r0 + (R - r0) * t, o = [0, y, 0];
  const out = [[rs, x(0)], [r0, x(0)], [R, x(1)], [rs, x(1)]], into = [[rs, x(0) + f * T], [r0 - T + 2, x(0) + f * T], [R - T, x(1) - f * T], [rs, x(1) - f * T]];
  shell(s, out, into, w(body, g), w(C.inside, g), { o, n: 64, axis: 'x', step: 34 });
  // Kolnierz w polowie wysokosci: gorna czesc korpusu daje sie zdjac.
  for (const z of [-1, 1]) for (const k of [0, 1]) {
    const p = [[x(0.02), r0 * z], [x(0.98), R * z]];
    s.bar([p[0][0], y + (k ? 3 : -3), p[0][1] + 5 * z], [p[1][0], y + (k ? 3 : -3), p[1][1] + 5 * z], 13, w(k ? body : C.navy, g), 5);
  }
  const pins = Math.max(5, Math.round(L / 20)); for (let k = 0; k < pins; k++) for (const z of [-1, 1]) { const t = (k + 0.7) / (pins + 0.4); s.cyl([x(t), y + 5, (rr(t) + 7) * z], [x(t), y + 9, (rr(t) + 7) * z], 1.8, w(C.shaft, g), { n: 6 }); }
  for (const t of [0.03, 0.34, 0.66, 0.97]) s.revolve(ring(rr(t) - 2, rr(t) + 5, x(t) - 3.5, x(t) + 3.5), w(body, g), { o, n: 64, axis: 'x' });
  // Kierownice przykrecone do korpusu i wirnik z lopatkami.
  m.aim(0, y, 0, c.shaft);
  for (let k = 0; k < N; k++) {
    const t = 0.09 + 0.84 * k / (N - 1), X = x(t), tip = rr(t) - T - 1.2, h = hub + 9 * t, u = fat + 2 * t, n = blades + 2 * k;
    m.revolve(ring(rs - 1, h, X - u * 1.4, X + u * 1.4), C.shaft, { o, n: 28, axis: 'x' });
    for (let q = 0; q < n; q++) blade(m, X, y, TAU * q / n, h - 1, tip, u, 0.5 * f, C.blade);
    if (k < N - 1) {
      const t2 = t + 0.42 / (N - 1), X2 = x(t2), tip2 = rr(t2 - 0.5 * u / L) - T - 0.4;
      for (let q = 0; q < n; q++) blade(s, X2, y, TAU * (q + 0.5) / n, hub + 1 + 9 * t2, tip2, u * 0.7, -0.5 * f, w(C.tube, g));
    }
  }
  m.cyl([i.x0 - 16, y, 0], [i.x1 + 16, y, 0], rs - 2, C.shaft, { n: 20 });
  for (const d of [-1, 1]) { const q = c.seat(i, d); if (!q) continue; const [X, h] = q; s.box([X - h, y - 30, -17], [X + h, y + 4, 17], C.navy, { bevel: 3 }); s.cyl([X - h + 1, y, 0], [X + h - 1, y, 0], 14, C.navy, { n: 20 }); }
  c.bed(i.x0 - 26, i.x1 + 22, R * 0.85, y - 30, i);
  const base = Math.min(y - R - 9, c.under(i.cx, i.y0));
  for (const t of legs) for (const z of [-1, 1]) { const q = rr(t) * 0.72; s.box([x(t) - 6, base, z * q - 6], [x(t) + 6, y - rr(t) * 0.6, z * q + 6], z > 0 ? w(C.navy, g) : C.navy); }
}

/** Lopatka: waski skrecony klin od piasty do obwodu, wokol osi x. */
function blade(s, ...o) { s.one(() => foil(s, ...o)); }
function foil(s, x, y, a, r0, r1, wide, twist, f) {
  const c = Math.cos(a), d = Math.sin(a), at = (r, u, v) => { const X = x + u, t = v; return [X, y + r * c - t * d, r * d + t * c]; };
  const e = [[r0, 0.75], [r1, 1.15]].map(([r, k], n) => { const q = twist * (0.6 + 0.9 * n), u = wide * k, b = 0.55 - 0.2 * n; return [[-u, -u * q - b], [u, u * q - b], [u, u * q + b], [-u, -u * q + b]].map(p => at(r, ...p)); });
  const n1 = vec.unit(vec.cross(vec.sub(e[0][1], e[0][0]), vec.sub(e[1][0], e[0][0]))), n2 = n1.map(v => -v);
  const id = (k, i, n) => s.vertex(e[k][i], n, r0, 0, f);
  s.quad(id(0, 0, n1), id(0, 1, n1), id(1, 1, n1), id(1, 0, n1));
  s.quad(id(0, 3, n2), id(0, 2, n2), id(1, 2, n2), id(1, 3, n2));
  const t = [0, c, d]; s.quad(id(1, 0, t), id(1, 1, t), id(1, 2, t), id(1, 3, t));
}
/** Slup o dowolnym obrysie [x, z]. */
export function column(s, loop, y0, y1, f, step = 60) {
  const n = loop.length, c = loop.reduce((a, p) => [a[0] + p[0] / n, a[1] + p[1] / n], [0, 0]);
  for (let i = 0; i < n; i++) { const a = loop[i], b = loop[(i + 1) % n]; let e = vec.unit([b[1] - a[1], 0, a[0] - b[0]]); if (e[0] * (a[0] - c[0]) + e[2] * (a[1] - c[1]) < 0) e = e.map(v => -v); s.sheet([a[0], y0, a[1]], [b[0] - a[0], 0, b[1] - a[1]], [0, y1 - y0, 0], e, f, step); }
  s.one(() => { for (const [y, k] of [[y0, -1], [y1, 1]]) { const id = loop.map(p => s.vertex([p[0], y, p[1]], [0, k, 0], p[0], p[1], f)); for (let i = 1; i < n - 1; i++) s.face(id[0], id[i], id[i + 1]); } });
}
function calandria(c, i) {
  // CANDU: zbiornik lezy, a rysunek pokazuje go od czola. Kanaly paliwowe ida w glab.
  const s = c.s, g = G.vessel, R = i.hw, T = 11, D = 110, o = [i.cx, i.cy, 0];
  shell(s, [[0, -D], [R, -D], [R, D], [0, D]], [[0, -D + T], [R - T, -D + T], [R - T, D - T], [0, D - T]], w(C.vessel, g), w(C.inside, g), { o, n: 80, axis: 'z', step: 30 });
  for (const z of [-D + 6, -D / 2, D / 2, D - 6]) s.revolve(ring(R - 2, R + 7, z - 4, z + 4), w(C.vessel, g), { o, n: 80, axis: 'z' });
  for (const q of i.sockets) if (q.pipe) nozzle(c, { ...q, at: [q.at[0] + q.dir[0] * 0, q.at[1]] }, g, 16, 20);
  c.water({ shape: 3, x: i.cx, y0: i.cy, y1: i.cy, R: R - T, D: D - T, r: 0, at: i.at, group: g, glow: 1 });
  const base = c.under(i.cx, i.y0);
  for (const z of [-D + 14, D - 14]) { const k = z > 0 ? w(C.concrete, G.containment) : C.concrete; s.prism([[i.cx - R * 0.8, base], [i.cx + R * 0.8, base], [i.cx + R * 0.8, i.cy - R * 0.62], [i.cx + R * 0.5, i.cy - R * 0.87], [i.cx, i.cy - R - 1], [i.cx - R * 0.5, i.cy - R * 0.87], [i.cx - R * 0.8, i.cy - R * 0.62]], z - 12, z + 12, k); }
}
/** Separatory i osuszacze pary w gorze zbiornika BWR oraz oslona rdzenia. */
function innards(c, i, R) {
  const s = c.s, g = G.vessel, core = c.M.find('core');
  if (!core) return;
  const r = core.hw + 7;
  s.revolve(ring(r, r + 4, core.y0 - 12, core.y1 + 26), w(C.steel, g), { o: [i.cx, 0, 0], n: 56, step: 30 });
  const y = core.y1 + 26, top = i.y1 - i.r * 0.72;
  s.revolve([[0, y + 8], [r * 0.6, y + 7], [r + 4, y], [r + 4, y - 4], [r * 0.6, y + 3], [0, y + 4]], w(C.steel, g), { o: [i.cx, 0, 0], n: 56 });
  const n = 3, d = r / 3.4;
  for (let a = -n; a <= n; a++) for (let b = -n; b <= n; b++) if (Math.hypot(a, b) < n + 0.3) { const x = i.cx + a * d, z = b * d - d / 2; s.cyl([x, y + 4, z], [x, y + 40, z], 2.6, w(C.plain, g), { n: 8 }); s.cyl([x, y + 40, z], [x, y + 66, z], 5.2, w(C.plain, g), { n: 10 }); }
  const yd = y + 86; if (yd + 34 < top) for (let k = -4; k <= 4; k++) { const x = k * 13, z = Math.sqrt(Math.max(0, (R - 10) ** 2 - x * x)) * 0.92; s.box([i.cx + x - 3.6, yd, -z], [i.cx + x + 3.6, yd + 30, z], w(C.dryer, g)); }
  // Pompy strugowe w szczelinie przy scianie.
  for (let k = 0; k < 14; k++) { const a = TAU * (k + 0.5) / 14, q = (r + 4 + R) / 2, x = i.cx + q * Math.cos(a), z = q * Math.sin(a), h = core.y1 - core.y0; s.cyl([x, core.y0 - 10, z], [x, core.y0 + h * 0.55, z], 4.4, w(C.inside, g), { n: 8, r1: 3 }); s.cyl([x, core.y0 + h * 0.55, z], [x, core.y0 + h * 0.8, z], 3, w(C.inside, g), { n: 8, r1: 4.6 }); }
}
/** Na czym stoi rdzen: kosz ze stali z plytami w reaktorach wodnych, grafitowy lej w reaktorze z kulami. */
function seat(c, i, R) {
  const s = c.s, g = G.vessel, k = c.M.find('core'); if (!k || k.cx < i.x0 || k.cx > i.x1 || k.y0 < i.y0 || k.y1 > i.y1 || c.M.fuel === 'rbmk') return;
  const o = [k.cx, 0, 0], r = k.hw + Math.min(5, Math.max(2.5, (R - k.hw) * 0.4));
  if (c.M.fuel === 'pebble') {
    const f = w(C.graphite, g), T = Math.min(16, R - r - 4), H = k.y1 - k.y0, a = k.y0 - Math.min(H * 0.24, k.y0 - i.y0 - 34), b = k.y1 + Math.min(18, i.y1 - k.y1 - 30); if (T < 4) return;
    s.revolve([[9, a], [r + T, a], [r + T, b], [r, b], [r, k.y0], [9, a + 14]], f, { o, n: 56, step: 34 });
    s.revolve(ring(r + T - 1, r + T + 3, a - 6, b - 8), w(C.steel, g), { o, n: 56, step: 40 }); s.revolve(ring(9, 14, a - Math.min(40, a - i.y0 - 14), a), w(C.steel, g), { o, n: 20 });
    return;
  }
  const f = w(C.steel, g), T = Math.min(3.5, R - r - 1.5), up = Math.min(14, i.y1 - k.y1 - 30);
  if (T < 1.2) return;
  s.revolve(ring(r, r + T, k.y0 - 9, k.y1 + up), f, { o, n: 56, step: 30 }); s.revolve([[0, k.y0 - 9], [r, k.y0 - 9], [r, k.y0 - 3], [0, k.y0 - 3]], f, { o, n: 40 });
  for (let q = 0; q < 6; q++) { const a = TAU * (q + 0.5) / 6, x = k.cx + r * 0.62 * Math.cos(a), z = r * 0.62 * Math.sin(a); s.cyl([x, k.y0 - 9, z], [x, i.y0 + 13 + Math.max(0, i.r - Math.sqrt(Math.max(0, i.r ** 2 - Math.max(0, r * 0.62 - (i.hw - i.r)) ** 2))), z], 2.4, f, { n: 7 }); }
}
function room(i) {
  // Komory wodne po bokach: tam nie ma skroplin.
  const h = i.ducts.filter(d => Math.abs(d.pts[0][1] - d.pts[1][1]) < 1 && Math.abs(d.pts[0][0] - d.pts[1][0]) > 60);
  if (!h.length) return [i.x0, i.x1];
  const x = h.flatMap(d => d.pts.map(p => p[0]));
  return [Math.min(...x), Math.max(...x)];
}
/** Pek rur w skraplaczu: sciany sitowe, przegroda komory i rzedy rurek w glab. */
function bundle(c, i, D, g, f) {
  const s = c.s, rows = i.ducts.filter(d => Math.abs(d.pts[0][1] - d.pts[1][1]) < 1 && Math.abs(d.pts[0][0] - d.pts[1][0]) > 60);
  if (!rows.length) return;
  const [a, b] = room(i), ys = rows.map(d => d.pts[0][1]), dy = Math.abs(ys[1] - ys[0]) || 18, lo = Math.min(...ys) - dy * 0.75, hi = Math.max(...ys) + dy * 0.75, T = 9;
  for (const x of [a - 1, b + 1]) s.box([x - 2.5, i.y0 + T + 0.1, -D - 5], [x + 2.5, i.y1 - T - 0.1, D + 5], w(C.steel, g), { step: 30 });
  const wet = i.ducts.filter(d => !rows.includes(d) && Math.abs(d.pts[0][1] - d.pts[1][1]) < 1), side = wet[0] ? (Math.max(...wet[0].pts.map(p => p[0])) > i.cx ? 1 : -1) : 1;
  const [u, v] = side > 0 ? [b + 3, i.x1 - T] : [i.x0 + T, a - 3], mid = (ys[1] + ys[2]) / 2 || i.cy;
  s.box([u, mid - 2, -D - 5], [v, mid + 2, D + 5], w(C.steel, g));
  for (let n = 0, z = 0; z <= D - 6; n++, z += 13) for (const e of n ? [-1, 1] : []) for (const y of ys) for (const q of [-0.25, 0.25]) s.cyl([a, y + q * dy, e * z], [b, y + q * dy, e * z], 3.4, w(C.tube, g), { n: 7 });
  for (const t of [0.33, 0.66]) { const x = a + (b - a) * t; for (const z of [-1, 1]) s.box([x - 1.2, lo, z > 0 ? 6 : -D], [x + 1.2, hi, z > 0 ? D : -6], w(C.steel, g)); }
}
/** Agregat pradotworczy: silnik z chlodnica i pradnica na wspolnej ramie. Drugi, taki sam, stoi o `dx` i `dz` dalej. */
function genset(c, i, dx, dz) {
  const s = c.s, W = i.x1 - i.x0, z = 24, y = i.y0, x = t => i.x0 + dx + W * t, h = i.y1 - i.y0, Z = v => dz + v;
  s.box([x(0), y, Z(-z - 4)], [x(1), y + 7, Z(z + 4)], C.black, { bevel: 2 });
  s.box([x(0.12), y + 7, Z(-z * 0.7)], [x(0.6), y + h * 0.5, Z(z * 0.7)], C.motor, { bevel: 3 });
  for (let k = 0; k < 6; k++) for (const q of [-1, 1]) { const X = x(0.17 + 0.078 * k); s.cyl([X, y + h * 0.42, Z(q * 7)], [X, y + h * 0.72, Z(q * 15)], 4.4, C.machine, { n: 8 }); s.cyl([X, y + h * 0.7, Z(q * 14.5)], [X, y + h * 0.76, Z(q * 16.5)], 5.4, C.red, { n: 8 }); }
  s.cyl([x(0.14), y + h * 0.8, Z(0)], [x(0.58), y + h * 0.8, Z(0)], 4.5, C.copper, { n: 12 });
  s.cyl([x(0.62), y + h * 0.33, Z(0)], [x(0.93), y + h * 0.33, Z(0)], h * 0.27, C.orange, { n: 24 });
  for (let k = 0; k < 7; k++) s.revolve(ring(h * 0.2, h * 0.285, 0, 1.6), C.orange, { o: [x(0.65 + 0.038 * k), y + h * 0.33, Z(0)], axis: 'x', n: 16 });
  s.box([x(0.01), y + 7, Z(-z)], [x(0.09), y + h * 0.78, Z(z)], C.black); for (let k = 0; k < 9; k++) s.box([x(0.0) - 1, y + 12 + k * 5, Z(-z + 3)], [x(0.0) + 1, y + 14 + k * 5, Z(z - 3)], C.steel);
  s.box([x(0.7), y + h * 0.62, Z(-8)], [x(0.86), y + h * 0.86, Z(8)], C.machine, { bevel: 2 });
  c.led([x(0.78), y + h * 0.92, Z(0)], i.at + 5); c.stacks.push([i, exhaust(c, i, x(0.36), y + h * 1.12, Z(0))]);
  const base = c.under(i.cx + dx, y); if (c.M.hull || y - base > 90) pier(c, x(0), x(1), Z(-z - 4), Z(z + 4), y, base); else if (y - base > 2) s.box([x(0) - 5, base, Z(-z - 9)], [x(1) + 5, y - 0.1, Z(z + 9)], w(C.dark, G.gear), { step: 40 });
}
/** Podpora okraglego zbiornika: kolnierz i nogi do tego, co jest nizej. */
function collar(c, i, wide) {
  if (!c.M.hull) return chair(c, i);
  const base = c.under(i.cx, i.y0), y = i.y0 + i.r * 0.9, g = G.gear, k = i.hw * 0.74;
  c.s.revolve(ring(i.hw - 1, i.hw + 7, y - 4, y + 4), w(C.frame, g), { o: [i.cx, 0, 0], n: 40 });
  for (const x of [-1, 1]) for (const z of [-1, 1]) {
    const X = i.cx + x * k * 1.05, Z = z * k * 1.05, f = z > 0 ? w(C.frame, g) : C.frame;
    c.s.box([X - 4, base, Z - 4], [X + 4, y - 4, Z + 4], f); c.s.box([X - 8, base, Z - 8], [X + 8, base + 3, Z + 8], z > 0 ? w(C.dark, g) : C.dark);
  }
  if (y - base > 60) for (const z of [-1, 1]) { const f = z > 0 ? w(C.frame, g) : C.frame, q = k * 1.05; for (const e of [-1, 1]) c.s.bar([i.cx - e * q, base + 6, z * q], [i.cx + e * q, Math.min(y - 10, i.y0 - 4), z * q], 2.4, f); }
}
export function pier(c, x0, x1, z0, z1, top, base) {
  if (top - base < 2) return;
  top -= 0.1;
  if (top - base < 40) { c.s.box([x0 - 3, base, z0 - 3], [x1 + 3, top, z1 + 3], w(C.dark, G.gear), { step: 40 }); return; }
  c.s.box([x0 - 5, top - 5, z0 - 5], [x1 + 5, top, z1 + 5], w(C.frame, G.gear));
  stand(c, x0, x1, z0, z1, top - 5, base);
}
function flange(c, q, g) {
  const [x, y] = q.at, [dx, dy] = q.dir, r = (q.pipe ?? q.bore) / 2;
  c.s.cyl([x - dx * 9, y - dy * 9, 0], [x, y, 0], r + 3.4, w(C.vessel, g), { n: 16 });
  c.s.cyl([x - dx * 4, y - dy * 4, 0], [x + dx * 0.5, y + dy * 0.5, 0], r + 7, w(C.vessel, g), { n: 18 });
}
/** Zawor: korpus na rurze, trzpien i kolo. Zawor bezpieczenstwa ma sprezyne zamiast kola. */
function fitting(c, i, spring) {
  const s = c.s, m = c.m, g = G.gear, up = i.rot % 2 === 0, L = up ? i.hw : i.hh, bore = Math.max(...i.sockets.map(q => q.pipe ?? q.bore)) / 2;
  const D = up ? [1, 0] : [0, 1], N = up ? [0, 1] : [1, 0], at = (a, b, z = 0) => [i.cx + D[0] * a + N[0] * b, i.cy + D[1] * a + N[1] * b, z];
  const ax = up ? 'x' : 'y', r = bore + 6;
  // Korpus: beczka z przelotem, w srodku plyta, ktora zamyka droge.
  shell(s, [[bore - 1, -L + 4], [bore + 5, -L + 4], [r + 5, -8], [r + 5, 8], [bore + 5, L - 4], [bore - 1, L - 4]], [[bore - 1, -L + 5], [bore, -L + 5], [bore, L - 5], [bore - 1, L - 5]], w(C.vessel, g), w(C.inside, g), { o: [i.cx, i.cy, 0], axis: ax, n: 28 });
  for (const q of i.sockets) flange(c, q, g);
  s.cyl(at(0, r), at(0, r + 12), 8, w(C.vessel, g), { n: 16 }); s.cyl(at(0, r + 12), at(0, r + 16), 11, w(C.vessel, g), { n: 16 });
  if (spring) {
    for (let k = 0; k < 8; k++) s.revolve(ring(6, 8.6, 0, 2), w(k % 2 ? C.orange : C.black, g), { o: at(0, r + 17 + k * 3), axis: up ? 'y' : 'x', n: 16 });
    for (const e of [-1, 1]) s.bar(at(e * 11, r + 14), at(e * 11, r + 44), 2, w(C.steel, g));
    s.cyl(at(0, r + 41), at(0, r + 46), 13, w(C.vessel, g), { n: 16 }); m.aim(0, 0, 2, c.drive(() => 0)); m.cyl(at(0, 0), at(0, r + 50), 2, C.shaft, { n: 8 });
  } else {
    for (const e of [-1, 1]) s.bar(at(e * 7, r + 15), at(e * 4, r + 32), 2.4, w(C.vessel, g));
    const lift = c.drive((S, dt, was) => was + (S[i.at + 4] * (bore * 1.5) - was) * Math.min(1, dt * 4));
    m.aim(0, 0, 2, up ? lift : c.drive(() => 0));
    m.cyl(at(0, 0), at(0, r + 38), 1.9, C.shaft, { n: 8 });
    const y = r + 34, R = Math.min(14, bore + 5), o = at(0, y);
    m.revolve(ring(R - 1.6, R + 1.2, -1.4, 1.4), C.red, { o, axis: up ? 'y' : 'x', n: 28 });
    for (let k = 0; k < 3; k++) { const a = TAU * k / 6, e = up ? [R * Math.cos(a), 0, R * Math.sin(a)] : [0, R * Math.cos(a), R * Math.sin(a)]; m.bar(vec.add(o, e, -1), vec.add(o, e), 1.8, C.red); }
    // Plyta zamykajaca.
    m.box(vec.sub(at(0, 0), [up ? 2.5 : bore - 1, up ? bore - 1 : 2.5, bore - 2]), vec.add(at(0, 0), [up ? 2.5 : bore - 1, up ? bore - 1 : 2.5, 0]), C.steel);
  }
  s.box(vec.sub(at(0, r + 8), [5, 5, 24]), vec.add(at(0, r + 8), [5, 5, -8]), C.motor, { bevel: 1.5 });
  c.led(at(0, r + 8, -25).map((v, k) => k === 1 ? v + 8 : v), i.at + 5);
}
