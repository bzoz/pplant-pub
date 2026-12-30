// BWR i PWR od srodka i od zewnatrz: strop z rurami nad basenem, betonowe podpory i osłony w obudowie, drugi agregat, fundamenty,
// dach nad torem suwnicy i rury, ktore mijaja sie w glebi. Do tego wodor, ktory zrywa gore budynku, i to, co po nim zostaje.
// Wymiary sa z rysunku gry (`scene_dry.rs`), a tu dochodzi glebokosc.
import * as THREE from 'three';
import { GROUP as G, TAU, TEX, paint, w, ring, path, vec } from './solid.js';
import { C, person, rail } from './parts.js';
import { FIRE, SMOKE, STEAM, SPARK, CHIP, BLAZE, DUST, BUBBLE, air } from './havoc.js';
import { base, shared } from './look.js';

/** Najwyzej tyle stropu miesci sie miedzy lustrem wody a tym, co stoi nad nim. */
const DECK = 7;
/** Grubosc scian z betonu wewnatrz obudowy. */
const WALL = 12;

/** Plyta albo sciana o dowolnym obrysie [x, z], takze wkleslym. */
function slab(s, loop, y0, y1, f, top = f) {
  let area = 0; loop.forEach((p, k) => { const q = loop[(k + 1) % loop.length]; area += p[0] * q[1] - q[0] * p[1]; });
  const l = area < 0 ? [...loop].reverse() : loop, T = THREE.ShapeUtils.triangulateShape(l.map(p => new THREE.Vector2(...p)), []);
  s.one(() => {
    for (const [y, k, g] of [[y0, -1, f], [y1, 1, top]]) { const b = s.n; for (const p of l) s.vertex([p[0], y, p[1]], [0, k, 0], p[0], p[1], g); for (const t of T) s.face(b + t[0], b + t[1], b + t[2]); }
    l.forEach((p, k) => { const q = l[(k + 1) % l.length], d = [q[0] - p[0], q[1] - p[1]], L = Math.hypot(...d); if (L > 0.01) s.sheet([p[0], y0, p[1]], [d[0], 0, d[1]], [0, y1 - y0, 0], [d[1] / L, 0, -d[0] / L], f, 60); });
  });
}
/** Punkty luku od kata `a` do `b`. */
const arc = (x, z, r, a, b, n) => Array.from({ length: n + 1 }, (_, k) => { const t = a + (b - a) * k / n; return [x + r * Math.cos(t), z + r * Math.sin(t)]; });
/** Obudowa, w ktorej stoi element, albo nic. */
const shellOf = (c, i) => { const b = !c.M.hull && c.M.find('containment'); return b && i.cx > b.x0 && i.cx < b.x1 && i.cy > b.y0 && i.cy < b.y1 ? b : null; };
/** Jak gleboko siega to, co stoi w plaszczyznie rysunku. */
const reach = i => i.kind === 'pump' ? [-78, 18] : ['valve', 'relief', 'joint'].includes(i.kind) ? [-28, 16] : null;
/** To samo dla wszystkiego, co moze stac pod skraplaczem. */
const thick = i => i.span ?? reach(i) ?? (k => [-k, k])(i.kind === 'heater' ? i.hh + 8 : ['injection', 'accumulator', 'filter'].includes(i.kind) ? i.hw + 8 : 34);

// ---- Obudowa BWR: strop nad basenem ----------------------------------------------------------------------------

/**
 * Pod reaktorem lezy betonowy strop, a pod nim basen. Para z pekniętej rury nie ma innej drogi niz rury w stropie, ktore
 * koncza sie pod woda, i tam sie skrapla. Liczy sie to przed budowa, bo na stropie stoja rzeczy i spada na niego gruz.
 */
export function wetwell(c) {
  const { M } = c, con = c.boxed && M.fuel === 'bwr' && M.find('containment'), v = con && M.all('vessel').find(v => shellOf(c, v)); if (!v) return null;
  const line = con.y0 + 0.13 * (con.y1 - con.y0), R = con.hw - 16, r0 = v.hw * 0.97 + Math.abs(v.cx - con.cx) + 0.2;
  if (v.y0 - line < 26 || R - r0 < 30) return null;
  // Strop miesci sie pod zaworami i rurami, ktore leza nisko nad woda.
  const inside = x => x > con.x0 + 16 && x < con.x1 - 16, low = [];
  for (const i of M.items) if (['valve', 'pump'].includes(i.kind) && inside(i.cx) && i.y0 > line - 10) low.push(i.y0 - 4);
  for (const p of M.pipes) p.pts.forEach((a, k) => { const b = p.pts[k + 1]; if (b && Math.abs(a[1] - b[1]) < 1 && a[1] > line && (inside(a[0]) || inside(b[0]))) low.push(a[1] - p.w / 2 - 3); });
  const top = Math.max(line + 1 + DECK, Math.min(line + 15, ...low)), floor = con.y0 + 16, W = { con, v, line, top, y0: top - DECK, r0, R, foot: top - 0.62 * (top - floor), vents: [] };
  // Trzy kregi rur; w kazdym dwie leza w plaszczyznie rysunku, chyba ze biegnie tamtedy rura zaworu bezpieczenstwa.
  const down = M.pipes.flatMap(p => p.pts.filter((a, k) => { const b = p.pts[k + 1]; return b && Math.abs(a[0] - b[0]) < 1 && Math.min(a[1], b[1]) < top && Math.max(a[1], b[1]) > W.foot; }).map(a => a[0]));
  const n = Math.max(1, Math.round((R - r0) / 42));
  for (let k = 0; k < n; k++) { const r = r0 + (R - r0) * (k + 0.5) / n, m = 2 * Math.round(Math.PI * r / 50); for (let q = 0; q < m; q++) { const a = TAU * q / m, x = con.cx + r * Math.cos(a), z = r * Math.sin(a); if (Math.abs(z) > 18 || down.every(d => Math.abs(d - x) > 18)) W.vents.push([x, z]); } }
  return W;
}
function drywell(c, W) {
  const { s, M } = c, { con, top, y0, r0, R } = W, g = G.containment, o = [con.cx, 0, 0], stone = w(C.dark, g), steel = w(C.clad, g), floor = w(paint(0x76867f, { rough: 0.5, tex: TEX.floor }), g);
  s.revolve(ring(r0, R + 0.5, y0, top), stone, { o, n: 80, step: 40, paints: (k, a, b) => a[1] === top && b[1] === top ? floor : stone });
  s.revolve(ring(R - 9, R + 0.4, y0 - 6, y0 - 0.1), stone, { o, n: 80 });
  // Rury wystaja troche ponad strop, zeby woda z rozlewiska nie splywala nimi do basenu, a nad kazda jest daszek.
  for (const [x, z] of W.vents) s.revolve(ring(4.4, 6, W.foot, top + 5), steel, { o: [x, 0, z], n: Math.abs(z) < 18 ? 12 : 8 });
  c.lamp([con.cx + (r0 + R) / 2, y0 - 1, -R * 0.45], 150, [0.5, 0.46, 0.38]);
  // Rozdzielacz na koncu rury zaworu bezpieczenstwa: para wpada do wody setkami dziurek.
  for (const p of M.pipes) if (p.role === 'relief') { const e = [p.pts[0], p.pts.at(-1)].find(q => q[0] > con.x0 && q[0] < con.x1 && q[1] < top); if (e) { s.cyl([e[0] - 17, e[1] - 3, 0], [e[0] + 17, e[1] - 3, 0], p.w / 2 + 2, w(C.steel, G.pipes), { n: 14 }); for (const d of [-1, 1]) s.box([e[0] + d * 12 - 2, con.y0 + 15, -4], [e[0] + d * 12 + 2, e[1] - 6, 4], w(C.frame, G.pipes)); } }
  const a = -1.9, r = (r0 + R) / 2; person(c, con.cx + r * Math.cos(a), top, r * Math.sin(a), 0.6);
  note(c, 'Strop nad basenem', 'Para z pękniętej rury nie ma innej drogi niż rury w tym stropie. Kończą się pod wodą, więc para skrapla się w basenie, a ciśnienie w obudowie rośnie dużo wolniej.', g, [con.cx - R, y0, -R], [con.cx + R, top + 5, R], con.id);
}

// ---- Beton wewnatrz obudowy ------------------------------------------------------------------------------------

/** Najdalej do przodu siega beton za rurami, ktore ida w plaszczyznie rysunku. */
const front = (c, x0, x1, y0, y1) => -Math.max(12, ...c.M.pipes.filter(p => p.pts.some((a, k) => { const b = p.pts[k + 1]; return b && Math.max(a[0], b[0]) > x0 && Math.min(a[0], b[0]) < x1 && Math.max(a[1], b[1]) > y0 && Math.min(a[1], b[1]) < y1; })).map(p => p.w / 2 + 7));
/** Sciana, ktora nad pompa albo zaworem robi przejscie. */
function partition(c, x0, x1, z0, z1, y0, y1, f) {
  for (const o of c.M.items) { const d = reach(o); if (d && o.x1 > x0 - 6 && o.x0 < x1 + 6 && o.y1 > y0 && o.y0 < y1 && d[1] > z0 && d[0] < z1) y0 = Math.max(y0, o.y1 + 14); }
  if (y1 - y0 > 24) c.s.box([x0, y0, z0], [x1, y1, z1], f, { step: 60 });
}
/**
 * Wytwornica i stabilizator waza setki ton, wiec stoja na betonowej komorze, a nie na cienkich nogach. Beton jest za rurami:
 * z przodu zostaja dwie stalowe kolumny, ktore znikaja razem z przekrojem.
 */
export function chair(c, i) {
  const { s, M } = c, base = c.under(i.cx, i.y0), y = i.y0 + i.r * 0.9, R = i.hw, con = shellOf(c, i), g = con ? G.containment : G.gear, stone = w(C.concrete, g), k = R * 0.78, x0 = i.cx - R - 16, x1 = i.cx + R + 16;
  s.revolve(ring(R - 1, R + 9, y - 6, y + 2), w(C.frame, G.gear), { o: [i.cx, 0, 0], n: 40 });
  for (const q of [0, 1, 2, 3, 4, 5, 6, 7]) { const a = TAU * (q + 0.5) / 8; s.cyl([i.cx + (R + 5) * Math.cos(a), y + 2, (R + 5) * Math.sin(a)], [i.cx + (R + 5) * Math.cos(a), y + 7, (R + 5) * Math.sin(a)], 2.2, w(C.steel, G.gear), { n: 6 }); }
  const dark = w(C.dark, G.gear), leg = w(C.frame, G.gear); for (const e of [-1, 1]) { s.box([i.cx + e * k - 6, base, k - 6], [i.cx + e * k + 6, y - 6, k + 6], leg); s.box([i.cx + e * k - 12, base, k - 12], [i.cx + e * k + 12, base + 6, k + 12], dark); }
  // Tylna sciana mija silnik pompy, ktora stoi pod spodem, wiec siega az do dna.
  const under = M.items.filter(o => reach(o) && o.x1 > x0 && o.x0 < x1 && o.y1 > base && o.y0 < y), zf = front(c, x0, x1, base, y + 4), zb = Math.min(-R - 32, ...under.map(o => reach(o)[0] - WALL - 12)), n = Math.sqrt((R + 2) ** 2 - zf * zf), a = Math.atan2(zf, n);
  // Plyta pod kolnierzem obejmuje zbiornik od tylu.
  slab(s, [[x0, zb], [x1, zb], [x1, zf], ...arc(i.cx, 0, R + 2, a, -Math.PI - a, 14), [x0, zf]], y - 24, y - 6, stone);
  const top = y - 24.1; if (top - base < 20) return;
  partition(c, x0, x1, zb, zb + WALL, base, top, stone); partition(c, x0, x0 + WALL, zb + WALL + 0.1, zf, base, top, stone); partition(c, x1 - WALL, x1, zb + WALL + 0.1, zf, base, top, stone);
  // Wysoka komora ma w polowie strop, ktory spina sciany.
  for (let q = 1, m = Math.floor((top - base) / 150); q <= m; q++) { const h = base + (top - base) * q / (m + 1); partition(c, x0 + WALL + 0.1, x1 - WALL - 0.1, zb + WALL + 0.1, zf - 6, h - 5, h + 5, stone); }
  note(c, i.kind === 'boiler' ? 'Podpora wytwornicy' : 'Podpora stabilizatora', 'Pełen zbiornik waży setki ton. Trzyma go betonowa komora, która zasłania też promieniowanie i nie da się oderwać pękniętej rurze.', g, [x0, base, zb], [x1, y - 6, zf]);
}
/** Pompa w obudowie stoi na slupie z betonu, a nie na stelazu w wodzie. Zwraca, czy to wziela na siebie. */
export function block(c, i, z0, z1, top) {
  if (!shellOf(c, i)) return false; const base = c.under(i.cx, i.y0), f = w(C.concrete, G.gear); if (top - base < 2) return true;
  c.s.box([i.cx - 25, base, z0 - 5], [i.cx + 25, top - 0.1, z1 + 6], f, { step: 50 }); if (top - base > 30) c.s.box([i.cx - 31, base, z0 - 11], [i.cx + 31, base + 9, z1 + 12], w(C.dark, G.gear)); return true;
}
/** Sciana oslonowa za zbiornikiem reaktora. Przod jest otwarty, bo tedy ida rury z rysunku. */
function shield(c) {
  const { M, s } = c, v = M.all('vessel').find(v => shellOf(c, v)), con = v && shellOf(c, v); if (!v || M.heavy || M.gas || v.hw < 40) return;
  const T = 14, R = Math.min(v.hw + 42, con.hw - Math.abs(v.cx - con.cx) - 74), base = c.well ? c.well.top : con.y0 + 15, top = v.y0 + (v.y1 - v.y0) * (c.well ? 0.74 : 0.66), z = 30, g = G.containment, f = w(C.concrete, g); if (R < v.hw + 22) return;
  if (M.items.some(i => i.kind === 'pump' && shellOf(c, i) && Math.abs(Math.hypot(i.cx - v.cx, 46) - R) < 44)) return;
  const a = Math.asin(z / R), b = Math.asin(z / (R + T)); slab(s, [...arc(v.cx, 0, R, -a, -Math.PI + a, 28), ...arc(v.cx, 0, R + T, -Math.PI + b, -b, 28)], base, top, f, w(C.floor, g));
  // Otwory na rury z drugiej petli i pomost z porecza na koronie.
  for (const q of [-0.62, 0.62]) { const t = -Math.PI / 2 + q, y = base + (top - base) * 0.78, d = [Math.cos(t), Math.sin(t)]; s.cyl([v.cx + d[0] * (v.hw - 2), y, d[1] * (v.hw - 2)], [v.cx + d[0] * (R + 1), y, d[1] * (R + 1)], c.well ? 9 : 14, w(C.steel, g), { n: 16 }); }
  rail(c, top, arc(v.cx, 0, R + T - 3, -b - 0.05, -Math.PI + b + 0.05, 14), w(C.rail, g));
  note(c, 'Ściana osłonowa reaktora', 'Beton wokół zbiornika pochłania neutrony i promieniowanie gamma. Dzięki niemu urządzenia w obudowie mniej się starzeją, a po wyłączeniu można tu wejść.', g, [v.cx - R - T, base, -R - T], [v.cx + R + T, top, -z]);
}

// ---- Fundamenty ------------------------------------------------------------------------------------------------

/** Skraplacz z woda wazy ponad tysiac ton. Stoi na plycie, a ta na scianach z betonu, ktore ida przez strop az do fundamentu. */
export function plinth(c, i, D) {
  const { s, M } = c, f = w(C.concrete, G.gear), dark = w(C.dark, G.gear), wide = i.x1 - i.x0, d = D * 0.86, T = 13, y1 = i.y0 - 11;
  const ground = c.ground(i.cx), decks = [...new Set(c.slabs.filter(q => i.cx > q.x0 && i.cx < q.x1 && q.y < i.y0 - 0.5 && q.y > ground).map(q => q.y))].sort((a, b) => a - b), base = decks.at(-1) ?? ground;
  if (i.y0 - base < 1.5) return; if (i.y0 - base < 14) { s.box([i.x0 - 6, base, -d], [i.x1 + 6, i.y0 - 0.1, d], f, { step: 60 }); }
  else s.box([i.x0 - 6, y1, -d], [i.x1 + 6, i.y0 - 0.1, d], f, { step: 60 });
  const at = wide > 190 ? [0.09, 0.5, 0.91] : [0.14, 0.86], levels = [ground, ...decks];
  levels.forEach((y0, k) => {
    const top = k + 1 < levels.length ? levels[k + 1] - 9.1 : y1 - 0.1; if (top - y0 < 6) return;
    for (const t of at) {
      const x = i.x0 + wide * t, things = [...M.items.filter(o => o !== i && !['containment', 'crane'].includes(o.kind)), ...c.sets].filter(o => o.x1 > x - T - 5 && o.x0 < x + T + 5 && o.y0 < top && o.y1 > y0), pipe = M.pipes.some(p => p.pts.some((a, k) => { const b = p.pts[k + 1]; return b && Math.max(a[0], b[0]) > x - T - 3 && Math.min(a[0], b[0]) < x + T + 3 && Math.max(a[1], b[1]) > y0 && Math.min(a[1], b[1]) < top; }));
      // Tam, gdzie pod skraplaczem stoi maszyna albo biegnie rura, zamiast sciany sa slupy przed nia i za nia.
      const parts = things.length || pipe ? [[-d, Math.min(-20, ...things.map(o => thick(o)[0])) - 4], [Math.max(20, ...things.map(o => thick(o)[1])) + 4, d]] : [[-d, d]];
      for (const [a, b] of parts) if (b - a > 14) { s.box([x - T, y0, a], [x + T, top, b], f, { step: 60 }); s.box([x - T - 6, y0, a - 3], [x + T + 6, y0 + 7, b + 3], dark); }
    }
  });
  note(c, 'Fundament skraplacza', 'Skraplacz z wodą waży ponad tysiąc ton. Beton pod nim sięga aż do płyty pod budynkiem, żeby nic nie osiadło i wał turbiny się nie skrzywił.', G.gear, [i.x0 - 6, base, -d], [i.x1 + 6, i.y0 - 1, d]);
}
/** Lawa pod chlodnia: betonowy pierscien szerszy od basenu. */
export function footing(c, i) {
  const f = w(C.concrete, G.gear), W = i.hw; c.s.revolve([[0, -4.4], [W + 15, -4.4], [W + 15, 2], [W + 8, 6], [W + 0.2, 6], [W + 0.2, -0.1], [0, -0.1]], f, { o: [i.cx, i.y0, 0], n: 64, step: 60 });
  note(c, 'Fundament chłodni', 'Szeroki pierścień z betonu przenosi na grunt ciężar płaszcza i siłę wiatru. Płaszcz ma tylko kilkanaście centymetrów grubości.', G.gear, [i.cx - W - 15, i.y0 - 4, -W - 15], [i.cx + W + 15, i.y0 + 6, W + 15]);
}

// ---- Dwa agregaty ----------------------------------------------------------------------------------------------

/** Gdzie stoi drugi agregat: obok pierwszego albo za nim, zawsze na tym samym pietrze, bo od wysokosci zalezy, czy zaleje go fala. */
export function spare(c, i) {
  const h = c.houses.find(h => i.cx > h.x0 && i.cx < h.x1); if (c.M.hull || !h) return null;
  const W = i.x1 - i.x0, H = i.y1 - i.y0, base = c.under(i.cx, i.y0), top = i.y0 + 0.95 * H, others = c.M.items.filter(o => o !== i && !['containment', 'crane'].includes(o.kind)), stairs = h.kind === 'hall' ? h.x1 - c.T - 36 : h.x1 - c.T - 12, gaps = [30, 44, 60, 80, 110];
  const fits = (dx, dz) => {
    const a = i.x0 + dx - 10, b = i.x1 + dx + 10; return a > h.x0 + c.T + 6 && b < stairs && Math.abs(c.under(i.cx + dx, i.y0) - base) < 1
      && others.every(o => o.x1 < a || o.x0 > b || o.y0 - (o.kind === 'condenser' ? 13 : 8) >= top || o.y1 < base || (dz && (reach(o)?.[0] ?? -200) > dz + 34)) && c.M.pipes.every(p => p.pts.every((q, k) => { const t = p.pts[k + 1]; return !t || dz || Math.max(q[0], t[0]) < a + 8 || Math.min(q[0], t[0]) > b - 8 || Math.min(q[1], t[1]) - p.w / 2 - 6 > top || Math.max(q[1], t[1]) < base; }));
  };
  for (const e of [-1, 1]) for (const g of gaps) if (fits(e * (W + g), 0)) return [e * (W + g), 0];
  for (const e of [-0.55, 0.55, 0.3, -0.3, 0]) if (fits(W * e, -92)) return [W * e, -92];
  return null;
}
/** Wydech kazdego agregatu wychodzi przez sciane z tylu i idzie w gore ponad dach: spalin w hali nikt by nie przezyl. */
export function exhaust(c, i, x, y, z) {
  for (const q of c.slabs) if (x > q.x0 && x < q.x1 && q.y > y - 24 && q.y < y + 30) y = q.y - 27;
  const over = c.M.items.find(o => o.kind === 'condenser' && x > o.x0 - 8 && x < o.x1 + 8 && o.y0 > y - 40 && o.y0 - 22 < y); if (over) y = over.y0 - 22;
  const { s } = c, h = c.houses.find(h => i.cx > h.x0 && i.cx < h.x1), f = C.clad;
  if (!h || c.M.hull) { s.tube(path([[x, y - 22, z], [x, y, z], [x, y, z - 53]], 8), 4, f, { n: 10 }); return [x, y + 3, z - 56]; }
  const gen = c.M.find('generator'), D = h.D, up = h.top + 34; s.tube(path([[x, y - 22, z], [x, y, z], [x, y, -D - 17]], 10), 5, f, { n: 10 }); s.box([x - 9, y - 9, -D - 3], [x + 9, y + 9, -D + c.T + 3], C.frame);
  s.cyl([x, y, -D - 17], [x, y + 46, -D - 17], 9, f, { n: 16 }); s.cyl([x, y + 40, -D - 17], [x, up, -D - 17], 5, f, { n: 12 }); s.cyl([x, up, -D - 17], [x, up + 3, -D - 17], 6.4, C.black, { n: 12 });
  for (let q = y + 90; q < up - 20; q += 130) s.box([x - 7, q, -D - 24], [x + 7, q + 4, -D + 1], C.frame);
  return [x, up + 8, -D - 17];
}

// ---- Dach nad torem suwnicy ------------------------------------------------------------------------------------

/** Tor suwnicy poza budynkiem ma lekki dach na kratowych slupach: pojemnika z paliwem nie dzwiga sie w sniegu i na wietrze. */
export function canopy(c, i, D) {
  const { s } = c, busy = [...c.houses.map(h => [h.x0, h.x1]), ...c.M.all('containment').map(q => [q.x0 - 14, q.x1 + 14])].sort((a, b) => a[0] - b[0]), free = []; let from = i.x0 - 6;
  for (const [a, b] of busy) { if (a - from > 70) free.push([from, a - 0.5]); from = Math.max(from, b); } if (i.x1 + 6 - from > 70) free.push([from + 0.5, i.x1 + 6]);
  const front = z => z > 0 ? G.walls : G.none, Z = D + 24, eave = i.y0 + 62, rise = 26, h = z => eave + rise * (1 - Math.abs(z) / (Z + 14));
  for (const [a, b] of free) {
    const n = Math.max(1, Math.round((b - a) / 105)), xs = Array.from({ length: n + 1 }, (_, k) => a + 8 + (b - a - 16) * k / n);
    // Dwie polacie blachy; przednia znika razem ze scianami.
    for (const e of [-1, 1]) { const l = [[0, h(0)], [e * (Z + 14), h(Z + 14)], [e * (Z + 14), h(Z + 14) + 5], [0, h(0) + 5]]; s.prism(l.map(p => [-p[0], p[1]]), a, b, w(C.paleSiding, e > 0 ? G.walls : G.none), { axis: 'x' }); }
    for (const x of xs) {
      const y = c.under(x, i.y0 - 10), chord = eave - 9;
      for (const e of [-1, 1]) {
        const f = w(C.frame, front(e)), at = (z, y) => [x, y, e * z];
        // Slup z dwoch galezi: na wewnetrznej lezy szyna, zewnetrzna trzyma dach.
        s.box([x - 5, y, e * D - 5], [x + 5, i.y0 - 10, e * D + 5], f); s.box([x - 5, y, e * Z - 5], [x + 5, chord, e * Z + 5], f); s.box([x - 16, y - 2, e * (D + 12) - 26], [x + 16, y + 9, e * (D + 12) + 26], w(C.concrete, front(e)));
        const m = Math.max(2, Math.round((i.y0 - 10 - y) / 46)); for (let k = 0; k < m; k++) { const p = y + (i.y0 - 14 - y) * k / m, q = y + (i.y0 - 14 - y) * (k + 1) / m; s.bar(at(k % 2 ? D : Z, p), at(k % 2 ? Z : D, q), 3, f); }
        // Polowa kratownicy nad mostem suwnicy.
        s.bar(at(0, chord), at(Z, chord), 4, f); s.bar(at(0, h(0) - 2), at(Z, h(Z) - 2), 4, f); const t = 4; for (let k = 0; k < t; k++) { const p = Z * k / t, q = Z * (k + 1) / t; s.bar(at(p, k % 2 ? h(p) - 2 : chord), at(q, k % 2 ? chord : h(q) - 2), 2.6, f); }
      }
    }
    // Platwie i stezenie skrajnego pola.
    for (const e of [-1, 1]) { const f = w(C.frame, front(e)); for (const z of [0.36, 0.8]) s.bar([a + 4, h(Z * z) - 1, e * Z * z], [b - 4, h(Z * z) - 1, e * Z * z], 3, f); for (const x of xs.slice(0, -1)) { const q = xs[xs.indexOf(x) + 1], y = c.under(x, 0); if (q - x > 40) { s.bar([x, y + 14, e * Z], [q, i.y0 - 20, e * Z], 2.6, f); s.bar([q, y + 14, e * Z], [x, i.y0 - 20, e * Z], 2.6, f); break; } } }
    note(c, 'Dach nad torem suwnicy', 'Pojemnik z paliwem waży ponad sto ton. Suwnica przenosi go pod dachem, bo w wietrze i na śniegu nie wolno dźwigać takiego ciężaru.', G.walls, [a, eave - 12, -Z], [b, eave + rise, Z]);
  }
}

// ---- Rury, ktore sie mijaja ------------------------------------------------------------------------------------

/** Ktora rura na skrzyzowaniu schodzi w glab i o ile: ciensza, chyba ze zaraz obok ma zawor i nie zdazy. Oddaje liste dla kazdej rury. */
export function dodge(M) {
  const out = M.pipes.map(() => []), segs = M.pipes.flatMap((p, n) => p.pts.slice(1).map((b, k) => ({ n, k, a: p.pts[k], b, w: p.w }))), up = s => Math.abs(s.a[0] - s.b[0]) < 1;
  const way = s => { const p = M.pipes[s.n].pts, L = p.slice(1).map((b, k) => Math.hypot(b[0] - p[k][0], b[1] - p[k][1])); return [L.slice(0, s.k).reduce((a, b) => a + b, 0), L.reduce((a, b) => a + b, 0)]; };
  for (const v of segs.filter(up)) for (const h of segs.filter(s => !up(s) && s.n !== v.n)) {
    const x = v.a[0], y = h.a[1], over = (q, a, b) => q > Math.min(a, b) + 6 && q < Math.max(a, b) - 6; if (!over(y, v.a[1], v.b[1]) || !over(x, h.a[0], h.b[0])) continue;
    const room = (s, o) => { const [from, all] = way(s), at = from + Math.hypot(x - s.a[0], y - s.a[1]), hold = 0.6 * (o.w / 2 + 2.6); return Math.min(at, all - at) - hold - 6; };
    const thin = v.w < h.w || v.w === h.w && v.n > h.n ? v : h, fat = thin === v ? h : v, me = room(thin, fat) < 16 && room(fat, thin) > room(thin, fat) ? fat : thin, other = me === v ? h : v;
    out[me.n].push({ x, y, hold: 0.6 * (other.w / 2 + 2.6), dz: -(v.w + h.w) / 2 - 9 });
  }
  return out;
}
/** Lagodny luk w glab: rura znika za druga i wraca. `way` to droga z `path()`, `a` i `b` to miejsca, w ktorych musi byc juz w plaszczyznie rysunku. */
export function dip(way, list, a, b) {
  if (!list.length) return way; const spots = list.map(j => { let at = 0, best = 1e9; way.p.forEach((p, k) => { const q = way.p[k + 1]; if (!q) return; const d = vec.sub(q, p), L = vec.dot(d, d) || 1, t = Math.max(0, Math.min(1, ((j.x - p[0]) * d[0] + (j.y - p[1]) * d[1]) / L)), e = Math.hypot(p[0] + d[0] * t - j.x, p[1] + d[1] * t - j.y); if (e < best) { best = e; at = way.s[k] + (way.s[k + 1] - way.s[k]) * t; } }); const f = r => Math.max(7, Math.min(30, r - j.hold)); return { ...j, at, r0: f(at - a), r1: f(b - at) }; });
  const deep = s => { let z = 0; for (const j of spots) { const d = s - j.at, u = (Math.abs(d) - j.hold) / (d < 0 ? j.r0 : j.r1), t = Math.max(0, Math.min(1, 1 - u)); z = Math.min(z, j.dz * t * t * (3 - 2 * t)); } return z; };
  const near = s => spots.some(j => s > j.at - j.hold - j.r0 - 1 && s < j.at + j.hold + j.r1 + 1), P = [], S = [];
  way.p.forEach((p, k) => { P.push(p); S.push(way.s[k]); const q = way.p[k + 1]; if (!q) return; const L = way.s[k + 1] - way.s[k], m = Math.ceil(L / 4.5); for (let e = 1; e < m; e++) { const s = way.s[k] + L * e / m; if (near(s) || near(s + 4.5) || near(s - 4.5)) { P.push(vec.add(p, vec.sub(q, p), e / m)); S.push(s); } } });
  const p = P.map((q, k) => [q[0], q[1], q[2] + deep(S[k])]), n = p.length - 1;
  return { ...way, p, s: S, t: p.map((q, k) => vec.unit(vec.sub(p[Math.min(n, k + 1)], p[Math.max(0, k - 1)]))) };
}
/** Dwie rury do jednego krocca, na przyklad drugi wtrysk i woda zasilajaca: ciensza wchodzi w grubsza trojnikiem. */
export function tees(c, coat) {
  const { s, M } = c, same = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]) < 1;
  M.pipes.forEach((p, n) => M.pipes.forEach((q, m) => {
    if (n === m || p.w > q.w || p.w === q.w && n < m) return;
    for (const [e, a] of [[0, p.pts], [1, [...p.pts].reverse()]]) for (const [f, b] of [[0, q.pts], [1, [...q.pts].reverse()]]) {
      if (!same(a[0], b[0]) || p.ends[e][0] !== q.ends[f][0] || p.ends[e][1] !== q.ends[f][1]) continue;
      let k = 0; while (a[k + 1] && b[k + 1] && same(a[k + 1], b[k + 1])) k++; if (!a[k + 1] || !b[k + 1]) return;
      const d = vec.unit([a[k + 1][0] - a[k][0], a[k + 1][1] - a[k][1], 0]), u = vec.unit([b[k + 1][0] - b[k][0], b[k + 1][1] - b[k][1], 0]), along = vec.dot(d, u) > 0.9, L = [a, b].map(l => Math.hypot(l[k + 1][0] - l[k][0], l[k + 1][1] - l[k][1])); if (along && L[0] < L[1] + 20) return;
      const at = along ? [...b[k + 1], 0] : [...a[k], 0], r = q.w / 2 + 2.6, x = p.w / 2 + 2.6; s.cyl(vec.add(at, d, r * 0.4), vec.add(at, d, r + 15), r + 1, w(coat(q), G.pipes), { n: 20, r1: x + 1 }); s.cyl(vec.add(at, d, r + 15), vec.add(at, d, r + 19), x + 5, w(C.steel, G.pipes), { n: 20 }); return;
    }
  }));
}

// ---- Wodor -----------------------------------------------------------------------------------------------------

/**
 * Wodor pod dachem, jak w Fukushimie: krotki blysk, biala fala z kurzem, ktora schodzi po scianach i rozchodzi sie po ziemi, a potem
 * czarny slup, z ktorego sypia sie kawaly dachu. Liczy to same czastki, wiec nie trzeba nowych programow karty.
 */
export function bang(hv, at, wide, D) {
  const { puffs: p, c } = hv, [k, big] = air(), r = Math.random, ground = 6, h = c.boxed ? c.houses.find(q => q.big) : null, R = h ? 0 : wide + 40; hv.gas = { at, wide, t: 0 }; hv.shake = Math.max(hv.shake, 1.5); hv.flash = base.rich ? 0.8 : 0;
  hv.say('wybuch', 1.3, 0.55); hv.say('wybuch', 0.6, 0.9, 0.06); hv.say('rumble', 1.9, 150, 0.03, 7); hv.say('odlamki', 0.8, 0.75, 1.5); hv.say('odlamki', 0.5, 0.9, 3.2);
  p.puff(BLAZE, 80 * k, { at, wide, high: 40, deep: D, v: [0, 420, 0], spread: 560, size: 62 * big, life: 1.25, heat: 1.05 });
  // Jasna fala i kurz sa najdrozsze na karcie, bo zaslaniaja caly obraz: malo klebow, za to gestych.
  p.puff(STEAM, 58 * k, { at, wide: wide * 1.3, high: 50, deep: D * 1.3, v: [0, 260, 0], spread: 760, size: 96 * big, life: 2.6, grow: 1.4, alpha: 1.6 });
  p.puff(SMOKE, 170 * k, { at: [at[0], at[1] + 60, at[2]], wide: wide * 1.1, high: 90, deep: D, v: [20, 860, 0], spread: 430, size: 112 * big, life: 13, heat: 0.75, grow: 2.2, lift: 3.6 });
  p.puff(SPARK, 150 * k, { at, wide, high: 20, v: [0, 560, 0], spread: 700, size: 2.2, life: 2.2, heat: 1 }); p.puff(CHIP, 260 * k, { at, wide: wide * 1.2, high: 30, deep: D, v: [0, 520, 0], spread: 620, size: 4, life: 5 });
  // Kurz spada po scianach i toczy sie po ziemi we wszystkie strony.
  for (let i = 0, n = 120 * k; i < n; i++) {
    const a = r() * TAU, e = [Math.cos(a), Math.sin(a)], q = h ? Math.min(Math.abs((h.x1 - h.x0) / 2 / (e[0] || 1e-3)), Math.abs(h.D / (e[1] || 1e-3))) + 12 : R, x = (h ? (h.x0 + h.x1) / 2 : at[0]) + e[0] * q, z = e[1] * q, v = 240 + 620 * r(), low = r() < 0.6;
    if (c.houses.some(o => o !== h && x > o.x0 - 8 && x < o.x1 + 8 && Math.abs(z) < o.D + 8)) continue;
    p.puff(DUST, 1, { at: [x, low ? ground + 26 * r() : at[1] - (at[1] - 60) * r(), z], v: [e[0] * v, low ? 40 : -160, e[1] * v], spread: 60, size: (low ? 74 : 52) * big, life: 5.6, grow: 1.5, alpha: 1.4 });
  }
  // Kawaly dachu, za ktorymi ciagnie sie dym. Nie pala sie, wiec niczego nie zapalaja.
  const U = c.M.unit; hv.bombs = []; for (let i = 0; i < 6 + 16 * k; i++) { const a = r() * TAU, f = (3 + 13 * r() ** 1.3) * U, u = (16 + 24 * r()) * U; hv.bombs.push({ p: [at[0] + (r() - 0.5) * wide, at[1] + 20, (r() - 0.5) * D], v: [Math.cos(a) * f, u, Math.sin(a) * f], t: 0, size: 6 + 6 * r(), hits: 0, due: r() * 0.05, cold: true }); }
}
/** To, co zostaje po wybuchu: slup dymu, ktory slabnie, a potem jasna para znad rozbitego reaktora. */
export function wreckage(hv, dt) {
  const g = hv.gas, p = hv.puffs, [k, big] = air(), rate = n => n * dt * Math.sqrt(k); g.t += dt; const { at: [x, y, z], wide, t } = g;
  if (t < 3) p.puff(SMOKE, rate(80 * (1 - t / 3)), { at: [x, y, z], wide: wide * 0.9, high: 30, v: [20, 760 * (1 - t / 4), 0], spread: 170, size: 96 * big, life: 13, heat: 0.5, grow: 2.6, lift: 3 });
  const s = Math.max(0.16, Math.exp(-t / 14)); p.puff(SMOKE, rate(14 * s), { at: [x - 12, y - 60, z - 14], wide: wide * 0.5, high: 14, v: [22, 190, -10], spread: 44, size: 52 * big, life: 15, heat: 0.25, grow: 3, lift: 2.6, alpha: 0.9 });
  if (t > 1.5) p.puff(STEAM, rate(13), { at: [x + wide * 0.15, y - 70, z - 20], wide: wide * 0.6, high: 12, v: [18, 130, -8], spread: 36, size: 40 * big, life: 9, grow: 2.4, lift: 1.6, alpha: 0.75 });
}
/**
 * Para i wodor w calej obudowie. W Three Mile Island wodor spalil sie w srodku po kilku godzinach: cisnienie skoczylo, w sterowni
 * slychac bylo gluchy huk, a z zewnatrz nie bylo widac nic.
 */
export function inside(hv, S, dt, on, slow) {
  const { c, con, puffs: p } = hv, [k] = air(), fog = Math.min(1, S[60] / 0.12), w = c.well, z = -con.hw * 0.4, line = Math.min(con.y1, c.M.floor - S[con.at]);
  if (S[17] < 0.5) {
    const y0 = Math.max(line, w?.top ?? 0) + 40, y1 = con.y1 - 30; if (fog > 0.06 && y1 > y0) p.puff(STEAM, 15 * fog * dt * Math.sqrt(k), { at: [con.cx, (y0 + y1) / 2, z], wide: con.hw * 0.72, high: (y1 - y0) / 2, deep: con.hw * 0.4, v: [6, 10, 0], spread: 12, size: 46, life: 7, grow: 0.7, alpha: 0.42 * fog, cage: 0 });
    if (on('burn', S[61] > 0.5)) {
      slow(7); hv.shake = Math.max(hv.shake, 0.55); hv.flare = 1; hv.say('wybuch', 0.55, 0.42); hv.say('rumble', 0.9, 90, 0.05, 3);
      p.puff(BLAZE, 90 * Math.sqrt(k), { at: [con.cx, con.y1 - 90, z * 0.6], wide: con.hw * 0.75, high: 110, deep: con.hw * 0.4, v: [0, 90, 0], spread: 150, size: 44, life: 1.5, heat: 0.95, grow: 0.8, alpha: 0.85, cage: 0 }); p.puff(FIRE, 70 * Math.sqrt(k), { at: [con.cx, line + 70, z * 0.6], wide: con.hw * 0.7, high: 40, deep: con.hw * 0.4, v: [0, 330, 0], spread: 90, size: 26, life: 1.6, heat: 1, cage: 0 });
    }
  }
  hv.flare = (hv.flare ?? 0) * Math.exp(-dt * 1.4);
  // Para z peknietej rury schodzi do basenu przez strop i skrapla sie pod woda.
  if (w && hv.hall === 0 && S[52] > 0.004 && S[37] > 0.5 && line > w.foot + 4) { const near = w.vents.filter(v => v[1] < 8 && v[1] > -70); for (const v of near) p.puff(BUBBLE, 26 * Math.min(1, S[52] + 0.25) * dt * Math.sqrt(k), { at: [v[0], w.foot - 3, v[1] + 1], wide: 4, high: 2, v: [0, -30, 4], spread: 46, size: 3.4, life: 2.6, cage: 0, top: line - 1 }); }
}

// ---- Skladanie -------------------------------------------------------------------------------------------------

/** Rzecz bez wlasnych liczb: karta mowi, co to jest i po co. `id` pozyczy liczby od elementu. */
export const note = (c, name, about, group, lo, hi, id) => c.hits.push({ id: null, name, about, rows: id, group, lo, hi });

/** Wszystko, co nie nalezy do jednego elementu z rysunku. */
export function furnish(c) {
  if (c.well) drywell(c, c.well);
  if (!c.M.hull && !c.M.engine && !c.zgodna) shield(c);
}
