// Z projektu gracza powstaje makieta: podstawa, budynki dopasowane do rozstawionych elementow, same elementy i rury.
import * as THREE from 'three';
import { Solid, GROUP as G, TEX, TAU, paint, w, half, ring, path, vec } from './solid.js';
import { PARTS, C, rail, stand, person, ladder, pier, column } from './parts.js';
import { grounds, random } from './site.js';
import { WRECK, thrower, rubble } from './havoc.js';
import { body, isBlock } from './rbmk.js';
import { wetwell, spare, furnish, dodge, dip, tees } from './lwr.js';
import { torn, tray } from './shelter.js';
import { K } from './styl.js';
import { dziury } from './look.js';
import { HALA, miary, nadReaktorem } from './paliwo.js';
import { zgodna } from './zgodnie.js';
import { szyb, bez } from './pomosty.js';

/** Ruchome czesci: kazdy wierzcholek wie, wokol czego sie kreci i skad bierze polozenie. */
class Mover extends Solid {
  constructor() { super(); this.move = []; this.now = [0, 0, 0, 0]; }
  aim(x, y, kind, slot) { this.now = [x, y, kind, slot]; }
  vertex(...a) { this.move.push(...this.now); return super.vertex(...a); }
  /** Losy kawalkow leza w jednej tablicy za losami nieruchomych bryl. */
  geometry(base = 0, index) { const g = super.geometry(index), a = g.attributes.aPart.array; for (let k = 0; k < a.length; k++) if (a[k]) a[k] += base; g.setAttribute('aMove', new THREE.BufferAttribute(new Float32Array(this.move), 4)); return g; }
}

const MACHINES = ['turbine', 'low_turbine', 'generator', 'condenser', 'exchanger'];
/** To, co stoi na wspolnym wale. */
const SHAFT = ['turbine', 'low_turbine', 'generator'];
const OUTSIDE = ['tower', 'sea', 'yard', 'supply', 'filter', 'crane', 'nozzle', 'turbopump', 'tank', 'shield', 'reflector'];

/** Za stanem modelu leza polozenia ruchomych czesci, drogi plynu w rurach i stan kanalow wymiennikow. */
const SLOTS = 512;

/** Uklad z gry (y w dol) na uklad makiety: srodek w x, wysokosc od gruntu. */
export function convert(L) {
  const [a, , b] = L.reach, cx = (a + b) / 2, X = x => x - cx, Y = y => L.floor - y;
  const items = L.items.map(i => {
    const [x0, y0, x1, y1] = i.b, q = { ...i, x0: X(x0), x1: X(x1), y0: Y(y1), y1: Y(y0) };
    Object.assign(q, { cx: (q.x0 + q.x1) / 2, cy: (q.y0 + q.y1) / 2, hw: (q.x1 - q.x0) / 2, hh: (q.y1 - q.y0) / 2 });
    q.sockets = i.sockets.map(s => ({ ...s, at: [X(s.at[0]), Y(s.at[1])], dir: [Math.round(s.dir[0]), -Math.round(s.dir[1])] }));
    q.ducts = i.ducts.map(d => ({ ...d, pts: d.pts.map(p => [X(p[0]), Y(p[1])]) }));
    const n = i.inner, box = b => b && { x0: X(b[0]), x1: X(b[2]), y0: Y(b[3]), y1: Y(b[1]) };
    if (n?.reeds) { q.inner = body(n, X, Y); q.wide = q.inner.annex[1]; } else if (n) q.inner = { skin: n.skin, casing: box(n.casing), drum: box(n.drum), sump: Y(n.sump), axle: n.axle === undefined ? undefined : Y(n.axle) };
    q.axle = q.inner?.axle ?? q.cy;
    return q;
  });
  const pipes = L.pipes.map(p => ({ ...p, pts: p.pts.map(q => [X(q[0]), Y(q[1])]) }));
  const box = b => b && { x0: X(b[0]), x1: X(b[2]), y0: Y(b[3]), y1: Y(b[1]) };
  return { ...L, L, items, pipes, shift: cx, span: [X(a), X(b)], hull: box(L.hull), shaft: box(L.shaft), find: k => items.find(i => i.kind === k), all: (...k) => items.filter(i => k.includes(i.kind)) };
}

export function build(L) {
  const M = convert(L), s = new Solid(), m = new Mover();
  const free = Math.ceil(L.len / 4) * 4, phases = free + SLOTS, records = phases + SLOTS;
  const c = {
    M, s, m, plate, H: Math.min(107, Math.max(26, 1.78 * L.unit)), waters: [], lamps: [], leds: [], ribbons: [], drives: [], slabs: [], houses: [], stacks: [], free, phases, records, used: 0,
    // Rzeczy, ktorych nie ma na rysunku, a da sie je kliknac, i drugie agregaty.
    hits: [], sets: [], otwory: [],
    drive(f) { c.drives.push(f); return free + c.drives.length - 1; },
    water(o) { c.waters.push(o); },
    lamp(p, reach, rgb, f, size = [26, 3, 7]) { c.lamps.push([p[0], p[1] - 6, p[2], reach, rgb, c.lampSpan ?? 1e6]); if (f) s.box([p[0] - size[0], p[1] - size[1], p[2] - size[2]], [p[0] + size[0], p[1], p[2] + size[2]], f); },
    led(p, at) { c.leds.push([...p, at]); },
    ground: () => 0,
    /** Na czym stoi cos, co ma spod na wysokosci `y`. */
    under(x, y) {
      // W obudowie stoi sie na jej dnie, ktore przy scianie sie zaokragla.
      const b = M.hull ? null : M.find('containment'), d = b ? Math.abs(x - b.cx) - b.hw + 44 : 1e6;
      if (c.well && d < 28 && y >= c.well.top - 1) return c.well.top;
      if (d < 26 && y > b.y0 + 16) return b.y0 + 44 - Math.sqrt(784 - Math.max(0, d) ** 2);
      let top = c.ground(x); for (const q of c.slabs) if (x > q.x0 && x < q.x1 && q.y <= y + 0.5 && q.y > top) top = q.y;
      return top;
    },
    inside: x => c.houses.some(h => x > h.x0 && x < h.x1),
    deep: i => i.kind === 'exchanger' ? 62 : 88,
    roomAbove: (x, y) => Math.max(0, (c.houses.find(h => x > h.x0 && x < h.x1)?.top ?? c.sky ?? 1e4) - y - 30),
    domeRise: i => c.zgodna ? 1 : c.boxed ? 34 : i.hw * 0.5,
    /** Ile miejsca na wale jest do nastepnej maszyny po stronie `d` (-1 w lewo, 1 w prawo); 1e3, gdy wal sie tam konczy. */
    gap(i, d) { return Math.min(1e3, ...M.items.filter(o => o !== i && SHAFT.includes(o.kind) && Math.abs(o.axle - i.axle) < 25).map(o => d > 0 ? o.x0 - i.x1 : i.x0 - o.x1).filter(v => v > -4 && v < 170)); },
    /** Srodek i polowa szerokosci lozyska przy koncu maszyny: ciasna przerwe miedzy dwiema maszynami dzieli jedno lozysko, ktore stawia ta z lewej. */
    seat(i, d) { const g = c.gap(i, d); return g > 37 ? [d > 0 ? i.x1 + 12 : i.x0 - 12, 7] : d > 0 ? [i.x1 + g / 2, Math.max(3, Math.min(7, g / 2 - 2.5))] : null; },
    bed(x0, x1, z, top, i, right = true) {
      const base = c.under(i.cx, i.y0);
      if (M.hull) { if (i.y0 - base > 2) stand(c, i.x0 + 4, i.x1 - 4, -z + 4, z - 4, i.y0 + 2, base); return; }
      if (i.kind === 'generator') { s.box([i.x0 - 4, base, -z], [i.x1 + 4, i.y0 + 6, z], C.concrete, { step: 34 }); const e = right ? i.x1 + 5 : i.x0 - 25; s.box([e, base, -20], [e + 20, top + 10, 20], C.concrete); }
      else for (const d of [-1, 1]) { const q = c.seat(i, d); if (!q) continue; const h = Math.min(10, q[1] + 3), y = Math.max(base, i.axle - 46);
        // Przod slupa znika z reszta maszyny, zeby nie zaslanial rur pod turbina; zostaje glowica z lozyskiem.
        s.box([q[0] - h, base, -Math.max(24, z)], [q[0] + h, i.axle - 28, 0], C.concrete, { step: 34 }); s.box([q[0] - h, y, 0], [q[0] + h, i.axle - 28, 24], C.concrete); if (y > base) s.box([q[0] - h, base, 0.01], [q[0] + h, y - 0.1, 24], w(C.concrete, G.gear)); }
    },
    rest(i, D) { const base = c.under(i.cx, i.y0); if (i.y0 - base < 1.5) return; if (M.hull) { stand(c, i.x0 + 12, i.x1 - 12, -D * 0.62, D * 0.62, i.y0, base); return; } for (const t of [0.14, 0.5, 0.86]) for (const z of [-D * 0.62, D * 0.62]) { const x = i.x0 + (i.x1 - i.x0) * t; s.box([x - 12, base, z - 14], [x + 12, i.y0 - 0.1, z + 14], z > 0 ? w(C.concrete, G.gear) : C.concrete, { step: 40 }); } },
  };
  c.shaft = c.drive(S => S[6] % TAU);
  c.boxed = L.fuel === 'bwr' || !M.find('containment');
  if (L.hull) c.boxed = false;
  // Elektrownia zgodna ze schematem: hala paliwa stoi nad obudowa, tak jak na nim, a urzadzen, ktorych na nim nie ma, tu tez nie ma.
  c.zgodna = dziury.sa = zgodna(L); c.hala = miary(c); if (c.hala) c.boxed = true;
  plan(c);
  if (L.hull) decks(c);
  c.well = wetwell(c);
  for (const i of c.zgodna ? [] : M.all('diesel')) { const d = spare(c, i); if (d) c.sets.push({ id: i.id, kind: 'diesel', x0: i.x0 + d[0], x1: i.x1 + d[0], y0: i.y0, y1: i.y1, move: d, span: [d[1] - 32, d[1] + 32] }); }
  grounds(c);
  c.houses.forEach(h => house(c, h)); if (K) K.kinkiety(c, w(C.lit, G.walls));
  nadReaktorem(c);
  for (const i of M.items) {
    if (i.kind === 'containment' && L.hull) { drum(c, i); continue; }
    const own = { host: hostOf(c, i) };
    s.with(own, () => m.with(own, () => { try { (c.hala && HALA[i.kind] || PARTS[i.kind] || PARTS.other)(c, i); } catch (e) { console.warn('element', i.kind, e); } }));
  }
  pedestals(c); furnish(c);
  if (L.hull) boat(c);
  if (L.engine) cradle({ ...c, s: c.stage });
  pipes(c);
  s.with({ host: G.floor }, () => fittings(c));
  life(c);
  ruins(c); torn(c);
  c.box = c.box ?? new THREE.Box3(new THREE.Vector3(M.span[0] - 100, -60, -300), new THREE.Vector3(M.span[1] + 100, 800, 300));
  return c;
}
/** Za jaka podloga idzie element, gdy noz wejdzie gleboko: za dnem obudowy, za stropem budynku albo za niczym, gdy stoi na trawie. */
export function hostOf(c, i) {
  const b = c.M.find('containment'); if (b && b !== i && i.cx > b.x0 && i.cx < b.x1 && i.cy > b.y0 && i.cy < b.y1) return G.base;
  if (i.kind === 'crane') return G.walls;
  return c.M.engine ? G.gear : c.M.hull || c.inside(i.cx) ? G.floor : ['pump', 'valve', 'relief', 'injection', 'accumulator'].includes(i.kind) ? G.gear : undefined;
}

// ---- Rozmieszczenie budynkow -----------------------------------------------------------------------------------

/** Miejsce na sciane miedzy `a` i `b`: tam, gdzie wejdzie w najmniej elementow i nie nalozy sie na pionowa rure. */
function wallAt(c, a, b, T) {
  let best = b - T, cost = 1e9;
  for (let x = b - T; x >= a; x -= 2) {
    let v = Math.abs(b - T - x) * 0.12;
    for (const i of c.M.items) if (!['containment', 'crane'].includes(i.kind)) v += 6 * Math.max(0, Math.min(x + T + 4, i.x1) - Math.max(x - 4, i.x0));
    for (const p of c.M.pipes) for (let k = 0; k + 1 < p.pts.length; k++) if (Math.abs(p.pts[k][0] - p.pts[k + 1][0]) < 1) v += 5 * Math.max(0, Math.min(x + T, p.pts[k][0] + p.w / 2 + 4) - Math.max(x, p.pts[k][0] - p.w / 2 - 4));
    if (v < cost - 1e-6) { cost = v; best = x; }
  }
  return best;
}
const span = (l, a = 'x0', b = 'x1') => l.length ? [Math.min(...l.map(i => i[a])), Math.max(...l.map(i => i[b]))] : null;

function plan(c) {
  const { M } = c, T = 11;
  c.T = T;
  if (M.hull || M.engine) return;
  const mach = M.items.filter(i => MACHINES.includes(i.kind)), dome = !c.boxed && M.find('containment');
  const main = M.all('containment', 'vessel', 'pool', 'boiler', 'store', 'lid', 'pressurizer');
  const cooling = i => i.kind === 'pump' && ['cold', 'hot'].includes(i.role);
  const near = M.items.filter(i => !MACHINES.includes(i.kind) && !OUTSIDE.includes(i.kind) && !cooling(i) && i.kind !== 'diesel');
  const h = span(mach), r = span(main.map(i => i.wide ?? i)) ?? span(near) ?? [0, 0], deep = Math.max(150, ...main.map(i => i.kind === 'pool' ? Math.max(90, i.hw * 0.95) + 30 : i.kind === 'containment' ? i.hw + 34 : i.hw + 34));
  let hall = null, reactor = null;
  if (h) {
    h[0] -= 30; h[1] += M.find('generator') ? 48 : 26;
    const right = h[0] + h[1] > r[0] + r[1];
    if (right && r[1] < h[0] + 24) { const x = wallAt(c, r[1] + 4, h[0] + 18, T); hall = [x, h[1]]; reactor = [null, x + T]; }
    else if (!right && r[0] > h[1] - 24) { const x = wallAt(c, h[1] - 18, r[0] - 4, T); hall = [h[0], x + T]; reactor = [x, null]; }
    else if (r[1] < h[1] - 160) { hall = [r[1] + 4, h[1]]; reactor = [null, r[1] + 4 + T]; }
    else if (r[0] > h[0] + 160) { hall = [h[0], r[0] - 4]; reactor = [r[0] - 4 - T, null]; }
    else reactor = [Math.min(h[0], r[0] - 30), Math.max(h[1], r[1] + 30)];
  }
  reactor ??= [null, null];
  // Pompy i zawory, ktore nie sa w hali ani na dworze, tez stoja pod dachem.
  const out = near.filter(i => !hall || i.cx < hall[0] || i.cx > hall[1]), e = span(out) ?? r;
  const pod = c.hala ? M.all('store', 'supply', 'containment', 'vessel') : [], lo = reactor[0] ?? Math.min(e[0], r[0], ...pod.map(i => i.x0)) - 26, hi = reactor[1] ?? Math.max(e[1], r[1], ...pod.map(i => i.x1)) + 26;
  const top = l => Math.max(...l.map(i => i.y1));
  if (hall) {
    const list = M.items.filter(i => i.cx > hall[0] && i.cx < hall[1] && !OUTSIDE.includes(i.kind) && i.kind !== 'containment');
    c.houses.push({ kind: 'hall', x0: hall[0], x1: hall[1], top: top(mach) + 74, D: 165, items: list, shared: reactor[0] === null ? 'x0' : 'x1' });
  }
  if (dome) {
    c.sky = dome.y1 + dome.hw * 0.4;
    // Kopula stoi sama, a obok niej budynki pomocnicze.
    const side = near.filter(i => i.kind !== 'containment' && (i.cx < dome.x0 || i.cx > dome.x1) && !(hall && i.cx > hall[0] && i.cx < hall[1]));
    const left = side.filter(i => i.cx < dome.x0), right = side.filter(i => i.cx > dome.x1);
    const at = (l, x0, x1) => c.houses.push({ kind: 'annex', x0, x1, top: top(l) + 46, D: 128, items: l, dome });
    const [a, b] = [dome.x0, dome.x1];
    if (left.length) { const q = span(left)[0] - 28; hall && hall[1] < a ? at(left, hall[1] - T, a + 44) : at(left, q, a + 44); }
    if (right.length) { const q = span(right)[1] + 28; hall && hall[0] > b ? at(right, b - 44, hall[0] + T) : at(right, b - 44, q); }
    for (const h of c.houses) if (h.kind === 'annex') { const crane = M.find('crane'); h.top = Math.min(h.top, dome.y1 - 20); if (crane && crane.x0 < h.x1 && crane.x1 > h.x0) h.top = Math.max(h.top, crane.y1 + 56); if (Math.min(...h.items.map(i => i.y0)) > 300) h.low = Math.min(...h.items.map(i => i.y0)) - 40; }
  } else {
    const list = M.items.filter(i => i.cx > lo && i.cx < hi && !OUTSIDE.includes(i.kind)), con = M.find('containment'), crane = M.find('crane'), pool = M.find('pool') ?? (M.find('lid') && M.find('vessel'));
    const t = c.hala ? crane.y1 + 56 : Math.max(top(list) + 74, con ? con.y1 + 34 + 112 : 0, pool ? top([pool]) + 170 : 0, crane && crane.x0 < hi && crane.x1 > lo ? crane.y1 + 60 : 0);
    c.houses.push({ kind: 'reactor', x0: lo, x1: hi, top: t, D: Math.min(deep, 330), chord: c.hala ? 14 : undefined, items: list, shared: hall ? (reactor[0] === null ? 'x1' : 'x0') : null, con });
  }
  // Stropy: pod maszynami i pod tym, co wisi nad ziemia.
  for (const h of c.houses) {
    h.levels = [];
    // Hala nad obudowa jest na schemacie pusta w srodku: pomosty stawia dopiero spacer.
    if (c.hala && (h.con || h.kind === 'reactor' && M.items.some(isBlock))) continue;
    const add = (y, o = {}) => { if (y > 26 && y < h.top - 60 && !h.levels.some(l => Math.abs(l.y - y) < 34)) h.levels.push({ y, ...o }); };
    const t = h.items.filter(i => SHAFT.includes(i.kind));
    if (t.length) add(Math.min(...t.map(i => i.y0)) - 10, { deck: true });
    if (h.kind === 'reactor') {
      const lid = M.find('lid'), unit = M.items.find(isBlock);
      // Podloga hali nad RBMK to wierzch samego bloku.
      if (unit) add(unit.y1, { hole: { x: unit.cx, r: 1e9, box: [unit.wide.x0, unit.wide.x1] } });
      else if (h.con) add(h.con.y1 + 34 + 4, { hole: { x: h.con.cx, r: h.con.hw * 0.62 } });
      else if (lid) add(lid.y1 - 3, { hole: { x: lid.cx, r: lid.hw + 4 } });
      if (h.con) for (const k of [0.3, 0.62]) { const y = h.con.y0 + (h.con.y1 - h.con.y0) * k; if (!h.items.some(i => i.cx < h.con.x0 && Math.abs(i.y0 - 6 - y) < 90)) add(y, { hole: { x: h.con.cx, r: h.con.hw + 5 } }); }
    }
    const small = h.items.filter(i => (['condenser', 'exchanger', 'heater', 'injection', 'pump', 'accumulator', 'battery'].includes(i.kind) || !PARTS[i.kind]) && !(h.con && i.cx > h.con.x0 && i.cx < h.con.x1) && !(h.dome && i.cx > h.dome.x0 && i.cx < h.dome.x1)).sort((a, b) => a.y0 - b.y0);
    // Strop nie moze przeciac maszyny, ktora stoi obok na innej wysokosci: wtedy ta wyzsza dostaje dluzsze nogi.
    const through = y => h.items.some(o => o.y0 < y - 2 && o.y1 > y - 7 && ['heater', 'diesel', 'injection', 'pump', 'condenser', 'exchanger', 'low_turbine', 'turbine', 'accumulator', 'battery'].includes(o.kind)), below = i => i.y0 - (i.kind === 'heater' ? 26 : 9);
    for (const i of small) if (!h.levels.some(l => l.y <= i.y0 && i.y0 - l.y < 90) && !through(below(i))) add(below(i), h.con ? { hole: { x: h.con.cx, r: h.con.hw + 5 } } : h.dome ? { hole: { x: h.dome.cx, r: h.dome.hw + 5 } } : {});
    for (const l of h.levels) c.slabs.push({ x0: h.x0, x1: h.x1, y: l.y });
    if (c.zgodna && h.levels.length) h.szyb = szyb(c, h);
  }
}

/** Strop z okraglym otworem na zbiornik albo obudowe. */
function plate(s, x0, x1, z0, z1, y0, y1, f, top, hole) {
  const R = hole && hole.r, far = hole && [x0 - hole.x, x1 - hole.x, z0, z1];
  // Otwor, ktory nie miesci sie w plycie, wycina jej brzeg.
  const loop = [], inside = (x, z) => R && Math.hypot(x - hole.x, z) < R;
  if (!hole || (R < -far[0] && R < far[1] && R < -far[2] && R < far[3])) {
    const pts = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(p => new THREE.Vector2(...p)), h = hole ? [Array.from({ length: 64 }, (_, k) => new THREE.Vector2(hole.x + R * Math.cos(TAU * k / 64), -R * Math.sin(TAU * k / 64)))] : [];
    if (!hole) { s.box([x0, y0, z0], [x1, y1, z1], f, { step: 40, paints: { 3: top } }); return; }
    const all = [...pts, ...h[0]], T = THREE.ShapeUtils.triangulateShape(pts, h);
    for (const [y, k, g] of [[y0, -1, f], [y1, 1, top]]) { const b = s.n; for (const p of all) s.vertex([p.x, y, p.y], [0, k, 0], p.x, p.y, g); for (const t of T) s.face(b + t[0], b + t[1], b + t[2]); }
    rim(s, pts.map(p => [p.x, p.y]), y0, y1, f, 1); rim(s, h[0].map(p => [p.x, p.y]), y0, y1, f, -1, hole.x);
    return;
  }
  // Brzeg na lewo albo na prawo od okregu, po czesciach w z.
  const left = Math.abs(x0 - hole.x) > Math.abs(x1 - hole.x), n = 28;
  const edge = z => { const q = Math.abs(z) < R ? Math.sqrt(R * R - z * z) : 0; return left ? Math.min(x1, hole.x - q) : Math.max(x0, hole.x + q); };
  for (let k = 0; k <= n; k++) { const z = z0 + (z1 - z0) * k / n; loop.push([edge(z), z]); }
  loop.push([left ? x0 : x1, z1], [left ? x0 : x1, z0]);
  const v = loop.map(p => new THREE.Vector2(...p)), T = THREE.ShapeUtils.triangulateShape(v, []);
  for (const [y, k, g] of [[y0, -1, f], [y1, 1, top]]) { const b = s.n; for (const p of loop) s.vertex([p[0], y, p[1]], [0, k, 0], p[0], p[1], g); for (const t of T) s.face(b + t[0], b + t[1], b + t[2]); }
  rim(s, loop, y0, y1, f, 1);
}
function rim(s, loop, y0, y1, f, out, cx) {
  const n = loop.length, c = cx !== undefined ? [cx, 0] : loop.reduce((a, p) => [a[0] + p[0] / n, a[1] + p[1] / n], [0, 0]);
  for (let i = 0; i < n; i++) { const a = loop[i], b = loop[(i + 1) % n]; if (Math.hypot(b[0] - a[0], b[1] - a[1]) < 0.01) continue; let e = vec.unit([b[1] - a[1], 0, a[0] - b[0]]); if ((e[0] * ((a[0] + b[0]) / 2 - c[0]) + e[2] * ((a[1] + b[1]) / 2 - c[1])) * out < 0) e = e.map(v => -v); s.sheet([a[0], y0, a[1]], [b[0] - a[0], 0, b[1] - a[1]], [0, y1 - y0, 0], e, f); }
}

// ---- Budynek ---------------------------------------------------------------------------------------------------

const windowPane = (c, x, y, z, ww, hh, lit, side = 'z') => {
  if (hh < 12) return;
  const s = c.s, g = G.walls, f = w(C.frame, g), p = w(lit ? paint(0xd98f3c, { rough: 0.25, glow: 0.34 }) : C.glass, g), q = c.T / 2;
  const at = (a, b, d) => side === 'z' ? [x + a, y + b, z + d] : [x + d, y + b, z + a];
  s.box(at(-ww / 2, -hh / 2, -q - 0.7), at(ww / 2, hh / 2, q + 0.7), p);
  for (const e of [-1, 1]) for (const d of [-1, 1]) { s.box(at(e * ww / 2 - 1.3, -hh / 2 - 1.3, d * (q + 0.4) - 1), at(e * ww / 2 + 1.3, hh / 2 + 1.3, d * (q + 0.4) + 1), f); s.box(at(-ww / 2, e * hh / 2 - 1.3, d * (q + 0.4) - 1), at(ww / 2, e * hh / 2 + 1.3, d * (q + 0.4) + 1), f); }
  const n = Math.max(1, Math.round(hh / 34)); for (let k = 1; k < n; k++) for (const d of [-1, 1]) s.box(at(-ww / 2, -hh / 2 + hh * k / n - 0.6, d * (q + 0.6) - 0.6), at(ww / 2, -hh / 2 + hh * k / n + 0.6, d * (q + 0.6) + 0.6), f);
};

function house(c, h) {
  const { s, T } = c, g = G.walls, { x0, x1, top, D } = h, hall = h.kind === 'hall', big = h.big = h.kind === 'reactor';
  const out = w(hall ? C.green : big ? C.blueSiding : C.cream, g), low = w(C.concrete, g), pale = w(paint(hall ? 0xc9c9c0 : 0xc3c7c4, { rough: 0.75, tex: TEX.floor, scale: 0.8 }), g), base = h.low ?? 0;
  const skirt = base + Math.min(60, (top - base) * 0.16), step = 30, xs = [];
  // Sciany: cokol z betonu, wyzej blacha; od srodka jasny tynk.
  // Budynek reaktora jest z betonu, a lekka blacha oslania dopiero hale nad obudowa.
  const split = big ? (h.levels.filter(l => l.hole).map(l => l.y).sort((a, b) => b - a)[0] ?? top * 0.62) : skirt, body = big ? w(C.concrete, g) : out;
  // Slupy co przeslo; sciany i dach lekkiej hali nad reaktorem sa z plyt, bo wybuch moze ja rozrzucic.
  h.xs = xs; const n = Math.max(1, Math.round((x1 - x0) / 92)), bay = (x1 - x0) / n, torn = big && (h.con || c.M.fuel === 'rbmk'), low1 = Math.max(skirt, split);
  const from = [h.con?.cx ?? c.M.find('vessel')?.cx ?? (x0 + x1) / 2, low1, 0], cast = torn && thrower(c, 31, from, WRECK.hall), pot = c.M.fuel === 'rbmk' && torn && c.M.find('vessel'), lift = pot && thrower(c, 33, from, WRECK.roof), luck = random(32), rows = [low1, low1 + (top - 9 - low1) * 0.42, top - 9], fates = {};
  /** Plyta sciany: dolny rzad czesciowo zostaje na slupach, gorny leci. Nad dziura w murze nie ma na czym zostac. */
  const slab = (key, lo, hi, dir, paints, f = out, o) => {
    const mid = lo.map((v, k) => (v + hi[k]) / 2), size = lo.map((v, k) => hi[k] - v), bare = gap && dir[2] > 0 && gap[Math.max(0, Math.min(n - 1, Math.floor((mid[0] - x0) / bay)))] < split, stay = key.endsWith('0') && luck() < (pot ? 0.4 : 0.1) && !bare;
    const fate = fates[key] = stay ? null : key.endsWith('0') && luck() < (pot ? 0.35 : 0.2) && !bare ? { wreck: WRECK.hall, mid, land: [mid[0] + dir[0] * 9, mid[1] - 5, mid[2] + dir[2] * 9], axis: dir[2] ? [1, 0] : [0, 1], turn: (dir[2] || -dir[0]) * (0.2 + luck() * 0.35), hop: 4, T: 0.7, wait: luck() * 0.1 } : (pot && key[0] === 't' && Math.hypot(mid[0] - pot.cx, mid[2]) < pot.hw * 1.12 ? lift : cast)(mid, size, dir, o);
    s.with(fate, () => s.box(lo, hi, f, { step, paints }));
  };
  const zs = Array.from({ length: 6 }, (_, k) => -D + T + (2 * D - 2 * T) * k / 5);
  // To, co wisi na gornej plycie sciany, leci razem z nia.
  h.los = torn && ((name, u) => { const k = `${name === 'f' || name === 'b' ? Math.min(n - 1, Math.floor(u / bay)) : Math.min(4, Math.floor(u / (2 * D) * 5))}|1`; return fates[name + k] ?? fates['s' + k]; }); if (torn) h.rwie = low1;
  const upper = (a, b, inner, name) => {
    if (inner >= 4) for (let k = 0; k < n; k++) for (let j = 0; j < 2; j++) slab(`${name}${k}|${j}`, [x0 + bay * k, rows[j], a[1]], [x0 + bay * (k + 1), rows[j + 1], b[1]], [0, 0.2, inner === 4 ? 1 : -1], { [inner]: pale });
    else for (let k = 0; k < 5; k++) for (let j = 0; j < 2; j++) if (rows[j + 1] > a[2]) slab(`${name}${k}|${j}`, [a[0], Math.max(rows[j], a[2]), zs[k]], [b[0], rows[j + 1], zs[k + 1]], [inner === 1 ? -1 : 1, 0.2, 0], { [inner]: pale });
  };
  // W Czarnobylu runela tez sciana przy reaktorze: betonowe plyty osuwaja sie pod budynek i widac plonacy szyb.
  // Wodor w Fukushimie zerwal cala lekka hale, a miejscami takze beton pod jej podloga.
  const ragged = torn && h.con && split > skirt + 220 && n > 4 ? Array.from({ length: n }, (_, k) => { const q = k - Math.floor((h.con.cx - x0) / bay); return split - (q === 1 ? 170 : q === 2 || q === 0 ? 84 : 0); }) : null;
  const gap = pot && split > skirt + 120 ? Array.from({ length: n }, (_, k) => { const q = Math.abs(x0 + bay * (k + 0.5) - pot.cx); return q < bay * 0.6 ? split - 270 : q < bay * 1.6 ? split - 180 : q < bay * 2.3 ? split - 84 : split; }) : ragged, fall = gap && thrower(c, 35, from, WRECK.hall); if (gap) h.rwie = Math.min(h.rwie, ...gap); h.gap = gap && ((k, y) => k >= 0 && k < n && y > gap[k] ? fates[`p${k}|${Math.min(Math.floor((split - y) / 90), Math.round((split - gap[k]) / 90) - 1)}`] : null);
  const breach = (a, b, inner) => {
    for (let k = 0; k < n; k++) {
      const X = [x0 + bay * k, x0 + bay * (k + 1)], m = Math.round((split - gap[k]) / 90); s.box([X[0], skirt, a[1]], [X[1], gap[k], b[1]], body, { step, paints: { [inner]: pale } });
      for (let j = 0; j < m; j++) { const t = (split - gap[k]) / m, lo = [X[0], split - t * (j + 1), a[1]], hi = [X[1], split - t * j, b[1]], mid = lo.map((v, i) => (v + hi[i]) / 2); s.with(fates[`p${k}|${j}`] = fall(mid, [bay, t, T], [0, 0.2, 1], { near: 20, far: 130, hop: 30, up: [1, 7], fast: [1.6, 7] }), () => s.box(lo, hi, body, { step, paints: { [inner]: pale } })); }
    }
    // Brzeg wyrwy jest poszarpany: krzywe kawaly betonu i pogiete prety zbrojenia, ktore odslania dopiero wybuch.
    const q = random(36), z = (a[1] + b[1]) / 2, torn = (mid, size, turn, f) => s.with({ wreck: WRECK.hall, hidden: true, keep: true, mid, land: mid, axis: [0, 1], turn, hop: 0, T: 0.05, wait: 0.12 }, () => s.box(mid.map((v, i) => v - size[i] / 2), mid.map((v, i) => v + size[i] / 2), f, { bevel: 1.5 }));
    const tooth = (x, y) => torn([x, y, z + (q() - 0.5) * 3], [12 + 26 * q(), 14 + 34 * q(), T * (0.7 + 0.28 * q())], (q() - 0.5) * 2.4, body), rod = (x, y, up) => torn([x, y, z + (q() - 0.5) * T * 0.7], [1.5, 26 + 34 * q(), 1.5], (up ? 0 : 1.57) + (q() - 0.5) * 1.5, w(paint(0x5a3626, { rough: 0.9 }), g));
    for (let k = 0; k < n; k++) {
      if (gap[k] < split) for (let i = 0; i < 6; i++) { const x = x0 + bay * (k + (i + 0.15 + 0.7 * q()) / 6); tooth(x, gap[k] - 4 + 8 * q()); rod(x + 6 * q(), gap[k] + 12, true); }
      if (k + 1 < n && gap[k] !== gap[k + 1]) { const lo = Math.min(gap[k], gap[k + 1]), hi = Math.max(gap[k], gap[k + 1]), e = gap[k] < gap[k + 1] ? -1 : 1; for (let y = lo + 10; y < hi; y += 17) { tooth(x0 + bay * (k + 1) + e * -4, y + 6 * q()); if (q() < 0.6) rod(x0 + bay * (k + 1) + e * 14, y, false); } }
    }
  };
  const slabWall = (a, b, inner) => {
    s.box([a[0], base, a[1]], [b[0], skirt, b[1]], big ? w(C.dark, g) : low, { step, paints: { [inner]: low } });
    if (gap && inner === 4) breach(a, b, inner); else if (split > skirt + 1) s.box([a[0], skirt, a[1]], [b[0], split, b[1]], body, { step, paints: { [inner]: pale } });
    if (torn) { upper([a[0], a[1], 0], b, inner, inner === 5 ? 'b' : inner === 4 ? 'f' : inner ? 'l' : 'r'); return; }
    s.box([a[0], low1, a[1]], [b[0], top - 9, b[1]], out, { step, paints: { [inner]: pale } });
  };
  slabWall([x0, -D], [x1, -D + T], 5);
  slabWall([x0, D - T], [x1, D], 4);
  if (h.shared !== 'x0' || hall) if (!(h.dome && Math.abs(x0 - h.dome.x1) < 60)) slabWall([x0, -D + T], [x0 + T, D - T], 1);
  if (h.shared !== 'x1' || hall) if (!(h.dome && Math.abs(x1 - h.dome.x0) < 60) && !(h.dome && c.houses[0].kind === 'hall' && Math.abs(x1 - T - c.houses[0].x0) < 2)) slabWall([x1 - T, -D + T], [x1, D - T], 0);
  if (h.low) { s.box([x0, base - 9, -D], [x1, base, D], low, { step }); for (const x of [x0 + 34, x1 - 14]) for (const z of [-D + 12, D - 12]) { if (h.dome && Math.hypot(x - h.dome.cx, z) < h.dome.hw + 12) continue; s.box([x - 9, 0, z - 9], [x + 9, base - 9, z + 9], z > 0 ? low : C.concrete, { step }); } }
  // Sciana wyzszego budynku nad dachem nizszego.
  const roof = w(C.roof, g), over = 5;
  const rx0 = x0 - (h.shared === 'x0' ? 0 : over), rx1 = x1 + (h.shared === 'x1' ? 0 : over);
  if (h.dome) plate(s, rx0, rx1, -D - over, D + over, top - 9, top, pale, roof, { x: h.dome.cx, r: h.dome.hw + 3 });
  else if (torn) {
    // Dach pieciu plyt w glab: srodkowa lezy w poprzek plaszczyzny rysunku, wiec zaden styk nie wypada pod nozem.
    const X = k => k === 0 ? rx0 : k === n ? rx1 : x0 + bay * k, Z = k => k === 0 ? -D - over : k === 5 ? D + over : zs[k];
    for (let k = 0; k < n; k++) for (let j = 0; j < 5; j++) {
      slab(`t${k}|${j}`, [X(k), top - 9, Z(j)], [X(k + 1), top, Z(j + 1)], [0, 1, 0], { 3: roof }, pale, { hop: 190, near: 40, far: 380, up: [7, 21], fast: [2, 9] });
      s.with(fates[`t${k}|${j}`], () => { if (j === 0 || j === 4) { const z = j ? D + over - 4 : -D - over; s.box([X(k), top, z], [X(k + 1), top + 9, z + 4], w(C.cream, g)); } if (k === 0) s.box([rx0, top, Z(j) + (j ? 0 : 4)], [rx0 + 4, top + 9, Z(j + 1) - (j === 4 ? 4 : 0)], w(C.cream, g)); if (k === n - 1) s.box([rx1 - 4, top, Z(j) + (j ? 0 : 4)], [rx1, top + 9, Z(j + 1) - (j === 4 ? 4 : 0)], w(C.cream, g)); });
    }
  } else {
    s.box([rx0, top - 9, -D - over], [rx1, top, D + over], pale, { step: 40, paints: { 3: roof } });
    for (const z of [-D - over, D + over - 4]) s.box([rx0, top, z], [rx1, top + 9, z + 4], w(C.cream, g));
    for (const x of [rx0, rx1 - 4]) s.box([x, top, -D - over + 4], [x + 4, top + 9, D + over - 4], w(C.cream, g));
  }
  if (h.shared) { // Wyzszy z dwoch budynkow domyka sciane powyzej nizszego.
    const o = c.houses.find(q => q !== h && (Math.abs(q.x0 - (x1 - T)) < 2 || Math.abs(q.x1 - (x0 + T)) < 2));
    if (o && big && top > o.top + 10) { const x = h.shared === 'x1' ? x1 - T : x0, inner = h.shared === 'x1' ? 0 : 1; if (torn) { if (low1 > o.top + 10) s.box([x, o.top + 10, -D + T], [x + T, low1, D - T], body, { step, paints: { [inner]: pale } }); upper([x, 0, o.top + 10], [x + T], inner, 's'); } else s.box([x, o.top + 10, -D + T], [x + T, top - 9, D - T], out, { step, paints: { [inner]: pale } }); if (D > o.D) for (const e of [-1, 1]) s.box([x, base, e > 0 ? o.D : -D + T], [x + T, o.top + 10, e > 0 ? D - T : -o.D], out, { step }); }
  }
  // Slupy, okna i swiatla.
  const free = (x, z) => !(h.dome && Math.hypot(x - h.dome.cx, z) < h.dome.hw + 14);
  for (let k = 0; k <= n; k++) xs.push(Math.min(x1 - T - 5, Math.max(x0 + T + 5, x0 + bay * k)));
  const inner = w(C.frame, g);
  for (const x of xs) {
    if (!free(x, D)) continue;
    for (const e of [-1, 1]) {
      // Slup przy wyrwie peka razem z plyta obok.
      const k = Math.round((x - x0) / bay), low = gap && pot && e > 0 && k > 0 && k < n ? Math.max(gap[k - 1], gap[k]) : top, post = (y0, y1) => { s.box([x - 5, y0, e * (D - T - 9)], [x + 5, y1, e * (D - T)], inner); s.box([x - 6, y0, e * D], [x + 6, y1, e * (D + 3.5)], w(hall ? C.cream : C.concrete, g)); };
      if (low >= split) post(base, top - 9); else { post(base, low); s.with(fall([x, (low + split) / 2, D], [12, split - low, 12], [0, 0.2, 1], { near: 20, far: 110, hop: 30, up: [1, 6], fast: [1.5, 6] }), () => post(low, split)); s.with(fall([x, (split + top) / 2, D], [12, top - split, 12], [0, 0.2, 1], { near: 20, far: 160, hop: 40, up: [2, 9], fast: [2, 8] }), () => post(split, top - 9)); }
    }
    if (big || hall) {
      const y = top - 9, w = h.chord ?? 32;
      // Kratownice nad szybem zrzuca wybuch, dalsze wisza dalej na slupach.
      s.with(pot && Math.abs(x - pot.cx) < pot.hw * 0.95 ? { wreck: WRECK.hall, mid: [x, y - 16, 0], land: [x + (x - pot.cx) * 0.5, split + 12, 30], axis: [0, 1], turn: 1.35, hop: 90, T: 2.2, wait: 0.05, far: { land: [x + (x - pot.cx) * 0.4, split - 6, 40], turn: (x < pot.cx ? 1 : -1) * 0.5, T: 2.9, hop: 206 } } : null, () => {
        s.box([x - 3, y - 6, -D + T], [x + 3, y, D - T], inner); s.box([x - 3, y - w, -D + T], [x + 3, y - w + 4, D - T], inner);
        const m = 10; for (let q = 0; q < m; q++) { const a = -D + T + (2 * D - 2 * T) * q / m, b = -D + T + (2 * D - 2 * T) * (q + 1) / m; s.bar([x, q % 2 ? y - 4 : y - w + 2, a], [x, q % 2 ? y - w + 2 : y - 4, b], 2.6, inner); }
      });
    }
  }
  const levels = [...h.levels.map(l => l.y), base].sort((a, b) => a - b);
  // Hala ma wysokie okna przy turbinie i pasy nizej; budynek reaktora tylko waski pas pod dachem i pare okien przy ziemi.
  const pane = (y, j, bayWide) => {
    const up = (levels[j + 1] ?? top) - y, last = j === levels.length - 1;
    if (up < 70) return null;
    if (big) return last ? [y + up * 0.60, bayWide * 0.8, Math.min(26, up * 0.3)] : j === 0 ? [y + Math.min(up * 0.5, 96), 34, 30] : null;
    if (hall && last) return [y + up * 0.5, Math.min(bayWide * 0.5, 50), Math.min(up * 0.62, 150)];
    return [y + up * 0.62, bayWide * 0.72, Math.min(up * 0.26, 44)];
  };
  for (let k = 0; k < n; k++) {
    const x = x0 + bay * (k + 0.5);
    levels.forEach((y, j) => {
      const q = pane(y, j, bay); if (!q) return;
      for (const e of [-1, 1]) if (free(x, D) && !(big && j === 0 && k < 2 && e > 0)) s.with(torn && q[0] > low1 ? fates[`${e > 0 ? 'f' : 'b'}${k}|1`] : null, () => windowPane(c, x, q[0], e * (D - T / 2), q[1], q[2], (k * 3 + j * 5 + (e > 0 ? 1 : 0)) % 4 === 1));
    });
  }
  for (const [e, x] of [['x0', x0 + T / 2], ['x1', x1 - T / 2]]) if (h.shared !== e && !(h.dome)) levels.forEach((y, j) => { const q = pane(y, j, 92); if (q) for (const z of [-0.5, 0.5]) s.with(torn && q[0] > low1 ? fates[`${e === 'x0' ? 'l' : 'r'}${z > 0 ? 3 : 1}|1`] : null, () => windowPane(c, x, q[0], z * (torn ? 0.8 : 1) * D, q[1], q[2], (j + (z > 0 ? 1 : 0)) % 3 === 0, 'x')); });
  if (big && split > skirt + 120) facade(c, h, xs, skirt, split);
  // Stropy z porecza i posadzka na ziemi.
  for (const l of h.levels) {
    // Tam, gdzie przez strop przechodzi wysoki zbiornik, zostaje szyb na cala glebokosc budynku.
    const a = x0 + (h.shared === 'x0' && !hall ? 0 : T), b = x1 - T, tall = l.hole ? l.hole.box ? [l.hole.box] : [] : h.items.filter(i => ['vessel', 'pool', 'boiler', 'store', 'pressurizer', 'tank'].includes(i.kind) && i.y0 < l.y && i.y1 > l.y - 9).map(i => [(i.wide ?? i).x0 - 5, (i.wide ?? i).x1 + 5]).sort((p, q) => p[0] - q[0]);
    let from = a; l.parts = []; for (const [p, q] of [...tall, [b, b]]) { if (p - from > 26) l.parts.push([from, Math.min(p, b)]); from = Math.max(from, q); }
    for (const [p, q] of l.parts) { for (const r of h.szyb ? bez([{ x0: p, x1: q, z0: -D + T, z1: D - T }], h.szyb) : [{ x0: p, x1: q, z0: -D + T, z1: D - T }]) plate(s, r.x0, r.x1, r.z0, r.z1, l.y - 9, l.y, w(C.concrete, G.floor), w(C.floor, G.floor), l.hole?.box ? null : l.hole); for (const [e, o] of [[p, 4], [q, -4]]) if (e !== a && e !== b) rail(c, l.y, [[e + o, -D + T + 4], [e + o, D - T - 4]], w(C.rail, g)); }
    for (const x of xs) if (free(x, 0) && l.parts.some(([p, q]) => x > p && x < q) && !(l.hole && Math.abs(x - l.hole.x) < l.hole.r + 12)) s.box([x - 4, l.y - 20, -D + T], [x + 4, l.y - 9, h.szyb && x > h.szyb.x0 - 6 && x < h.szyb.x1 + 6 ? h.szyb.z0 - 4 : D - T], w(C.frame, G.floor));
    if (l.hole && big && l.hole.r + 20 < Math.min(D, l.hole.x - x0, x1 - l.hole.x)) { const p = []; for (let k = 0; k <= 40; k++) { const a = TAU * k / 40; p.push([l.hole.x + (l.hole.r + 5) * Math.cos(a), (l.hole.r + 5) * Math.sin(a)]); } rail(c, l.y, p, w(C.rail, g)); }
  }
  if (!h.low) s.box([x0 + 1, 0, -D + 1], [x1 - 1, 1.6, D - 1], w(C.floor, G.slab), { step: 40 });
  // Suwnica pod dachem.
  if ((hall || big) && !(big && c.M.find('crane')) && !c.zgodna && x1 - x0 > 150) {
    const y = top - 48, z = D - T - 14;
    for (const e of [-1, 1]) { s.box([x0 + T, y - 9, e * z - 5], [x1 - T, y, e * z + 5], inner); for (const x of xs) if (free(x, D)) s.box([x - 4, y - 16, e > 0 ? z - 4 : -D + T], [x + 4, y - 9, e > 0 ? D - T : -z + 4], inner); }
    const t = hall ? c.M.find('turbine') ?? c.M.find('condenser') : h.con ?? c.M.find('vessel') ?? c.M.find('pool'), x = Math.min(x1 - 70, Math.max(x0 + 70, (t?.cx ?? (x0 + x1) / 2) + (hall ? -34 : 60)));
    // Po drugim wybuchu suwnica lezy na podlodze hali.
    s.with(pot ? { wreck: WRECK.hall, mid: [x, y + 7, 0], land: [x + 8, split + 10, 6], axis: [0.3, 0.95], turn: 0.13, hop: 24, T: 1.6, wait: 0.1, far: { T: 2, hop: 60 } } : null, () => {
    for (const e of [-15, 15]) s.box([x + e - 5, y, -z - 4], [x + e + 5, y + 14, z + 4], w(C.yellow, g));
    s.box([x - 19, y + 14, -70], [x + 19, y + 26, -34], w(C.navy, g), { bevel: 2 });
    s.bar([x, y + 14, -52], [x, y - 14, -52], 1.6, w(C.black, g)); s.box([x - 5, y - 24, -57], [x + 5, y - 13, -47], w(C.yellow, g), { bevel: 1.5 });
    });
  }
  // Lampy.
  const tall = [...levels, top - 26];
  for (let j = 0; j + 1 < tall.length; j++) { const y = j + 2 === tall.length ? top - 34 : tall[j + 1] - 21, m = Math.max(1, Math.round((x1 - x0) / 190)); if (tall[j + 1] - tall[j] > 50) for (let k = 0; k < m; k++) { const x = x0 + (x1 - x0) * (k + 0.5) / m; if (h.con && j < tall.length - 2 && Math.abs(x - h.con.cx) < h.con.hw + 10) continue; if (h.items.some(i => ['vessel', 'pool', 'boiler', 'store', 'pressurizer', 'tank'].includes(i.kind) && Math.abs(x - i.cx) < i.hw + 30 && y > i.y0 - 8 && y < i.y1 + 2)) continue; c.lampSpan = Math.max(60, Math.min(x - x0, x1 - x) - 2); c.lamp([x, y, -D * 0.45], Math.max(210, (tall[j + 1] - tall[j]) * 1.25), [0.62, 0.54, 0.40], w(C.lit, g)); c.lampSpan = undefined; } }
  // Na dachu.
  if (!h.dome) {
    for (let k = 0; k < Math.floor((x1 - x0) / 130); k++) { const x = x0 + 60 + k * 130, z = k % 2 ? -D * 0.45 : D * 0.35; if (x > x1 - 40) break; (h.fans ??= []).push([x - 8, top + 25, z], [x + 9, top + 25, z]); s.with(torn ? fates[`t${Math.min(n - 1, Math.floor((x - x0) / bay))}|${Math.max(0, zs.findIndex(v => v > z) - 1)}`] : null, () => { s.box([x - 20, top, z - 14], [x + 20, top + 20, z + 14], w(C.machine, g), { bevel: 2 }); s.cyl([x - 8, top + 20, z], [x - 8, top + 23, z], 7, w(C.black, g), { n: 14 }); s.cyl([x + 9, top + 20, z], [x + 9, top + 23, z], 7, w(C.black, g), { n: 14 }); }); }
    if (!torn) s.tube(path([[x0 + 30, top + 7, -D * 0.72], [x1 - 40, top + 7, -D * 0.72]], 8), 4, w(C.clad, g), { n: 8 });
  }
  // Drzwi: brama montazowa i mniejsze wejscie z daszkiem.
  if (!h.low) {
    const x = x0 + (x1 - x0) * (hall ? 0.8 : big ? 0.16 : 0.5), z = D, k = Math.min(1.7, c.H / 26);
    if (free(x, D)) {
      s.box([x - 30 * k, 0, z - T - 1], [x + 30 * k, 62 * k, z + 1.6], w(paint(0x6f7f88, { rough: 0.5, metal: 0.2, tex: TEX.siding, scale: 1.6 }), g)); s.box([x - 34 * k, 62 * k, z - 2], [x + 34 * k, 66 * k, z + 12], w(C.frame, g));
      const y = x + 58 * k; s.box([y - 8 * k, 0, z - T - 1], [y + 8 * k, 32 * k, z + 1.8], w(C.navy, g)); s.box([y - 13 * k, 35 * k, z], [y + 13 * k, 37 * k, z + 14], w(C.frame, g)); s.box([y - 4, 38 * k, z + 1], [y + 4, 40 * k, z + 4], w(C.lit, g));
      c.doors = [...(c.doors ?? []), [x, z]];
    }
    // Z tylu male drzwi: tu konczy sie korytarz, ktorym chodzi sie w spacerze (`tyl` w `teren.js`).
    if (hall || c.houses[0] === h && !c.houses.some(q => q.kind === 'hall')) {
      const L = c.M.unit, lewo = (c.M.items.find(i => ['vessel', 'pool', 'core'].includes(i.kind))?.cx ?? -1e4) <= (x0 + x1) / 2, e = Math.min(7 * L, 0.35 * (x1 - x0)), t = hall ? lewo ? x0 + e : x1 - e : (x0 + x1) / 2, m = Math.min(1.7 * L, 0.3 * (x1 - x0)); c.tyl = { x: t, z: -D }; if (t > x0 + m && t < x1 - m && free(t, -D)) { s.box([t - 0.7 * m, 0, -D - 1.8], [t + 0.7 * m, 1.45 * m, -D + T + 1], w(C.navy, g)); s.box([t - 1.1 * m, 1.6 * m, -D - 0.6 * m], [t + 1.1 * m, 1.7 * m, -D], w(C.frame, g)); s.box([t - 4, 1.75 * m, -D - 4], [t + 4, 1.85 * m, -D - 1], w(C.lit, g)); }
    }
  }
}

// ---- Wyposazenie -----------------------------------------------------------------------------------------------

/** Betonowe podpory zbiornikow i plyta pod obudowa. */
/** Betonowa sciana budynku reaktora: gzymsy, czerpnie i pas blachy pod dachem, gdzieniegdzie z wymieniona kaseta. */
function facade(c, h, xs, y0, y1) {
  const { s, T } = c, g = G.walls, { x0, x1, D } = h, r = random(7), tones = [C.blueSiding, C.paleSiding, C.deepSiding].map(f => w(f, g)), H = 27, rows = Math.floor((y1 - y0) * 0.62 / H);
  const tiles = (a, b, put) => { for (let j = 0; j < rows; j++) for (let q = 0; q < 2; q++) { if (j > rows * 0.52) break; const m = (b - a) / 2, u = a + m * q; put(u + 0.8, u + m - 0.8, y1 - (j + 1) * H + 0.8, y1 - j * H - 0.8, tones[r() < 0.93 ? 0 : r() < 0.6 ? 1 : 2]); } };
  for (const e of [-1, 1]) {
    for (let k = 0; k + 1 < xs.length; k++) tiles(xs[k] + 6, xs[k + 1] - 6, (a, b, u, v, f) => s.with(e > 0 && h.gap ? h.gap(k, (u + v) / 2) : null, () => s.box([a, u, e > 0 ? D - 1 : -D - 1.6], [b, v, e > 0 ? D + 1.6 : -D + 1], f)));
    for (const l of h.levels) if (l.y < y1 - 20 && l.y > y0 + 20) s.box([x0, l.y - 8, e > 0 ? D - 1 : -D - 4.5], [x1, l.y, e > 0 ? D + 4.5 : -D + 1], w(C.concrete, g), { step: 40 });
    // Czerpnie powietrza z zaluzja.
    const k = Math.min(xs.length - 2, 2), a = xs[k] + 14, b = xs[k + 1] - 14, y = y0 + 84;
    s.box([a, y, e > 0 ? D - 1 : -D - 2.4], [b, y + 40, e > 0 ? D + 2.4 : -D + 1], w(C.frame, g)); for (let q = 0; q < 6; q++) s.box([a + 3, y + 3 + q * 6, e > 0 ? D + 1 : -D - 4], [b - 3, y + 6.4 + q * 6, e > 0 ? D + 4 : -D - 1], w(C.dark, g));
  }
  if (h.shared !== 'x0') { const n = 3, m = 2 * D / n; for (let k = 0; k < n; k++) { tiles(-D + m * k + 6, -D + m * (k + 1) - 6, (a, b, u, v, f) => s.box([x0 - 1.6, u, a], [x0 + 1, v, b], f)); if (k) s.box([x0 - 3.5, h.low ?? 0, -D + m * k - 6], [x0, h.top - 9, -D + m * k + 6], w(C.concrete, g)); } ladder(c, x0 - 7, D * 0.5, 4, h.top + 12, 'z', w(C.rail, g)); }
}

function pedestals(c) {
  const { M, s } = c;
  if (M.hull || M.engine) return;
  const con = M.find('containment'), g = con && !c.zgodna ? G.containment : G.vessel;
  if (con && con.y0 > 1) s.revolve([[0, 0], [con.hw + 14, 0], [con.hw + 14, con.y0 - 4], [con.hw + 6, con.y0 + 1], [0, con.y0 + 1]], w(C.concrete, con ? G.containment : g), { o: [con.cx, 0, 0], n: 96, step: 60 });
  for (const v of M.all('vessel', 'pool')) {
    const inside = con && v.cx > con.x0 && v.cx < con.x1, base = inside ? con.y0 + 14 : c.under(v.cx, v.y0);
    if (v.y0 - base < 4 || (v.kind === 'vessel' && M.heavy) || isBlock(v)) continue;
    if (v.kind === 'pool') { for (const x of [v.x0 + 22, v.cx, v.x1 - 22]) for (const z of [-70, 0, 70]) s.box([x - 14, base, z - 14], [x + 14, v.y0, z + 14], w(C.concrete, g), { step: 40 }); continue; }
    // Misa pod rdzen ma byc widoczna i musi miec dokad splynac stop, wiec zbiornik stoi nad nia na slupach.
    if (inside && tray(M)) { for (let k = 0; k < 8; k++) { const a = TAU * (k + 0.5) / 8, q = v.hw * 0.84, up = v.y0 + v.r - Math.sqrt(Math.max(0, v.r * v.r - Math.max(0, q - (v.hw - v.r)) ** 2)); s.cyl([v.cx + q * Math.cos(a), base, q * Math.sin(a)], [v.cx + q * Math.cos(a), up - 1, q * Math.sin(a)], 7.5, w(C.concrete, g), { n: 12 }); } continue; }
    // Gora pierscienia idzie po dnie zbiornika: beton nie wchodzi w stal.
    const under = x => v.y0 - base - 1.2 + v.r - Math.sqrt(Math.max(0, v.r * v.r - Math.max(0, x - (v.hw - v.r)) ** 2)), a = v.hw * 0.7, b = v.hw * 0.97;
    s.revolve([[a, 0], [b, 0], ...Array.from({ length: 9 }, (_, k) => { const x = b - (b - a) * k / 8; return [x, under(x)]; })], w(C.concrete, g), { o: [v.cx, base, 0], n: 56, step: 34 });
  }
}

/** Drobiazgi, ktore wypelniaja hale: osuszacze, podgrzewacze, szafy i zbiorniki. Stoja z tylu, za plaszczyzna rysunku. */
function fittings(c) {
  if (c.zgodna) return;
  const { M, s } = c, hall = c.houses.find(h => h.kind === 'hall');
  if (hall) {
    const { x0, x1, D, T = c.T } = hall, z = -D + T, wide = x1 - x0, lv = hall.levels.map(l => l.y).sort((a, b) => a - b), deck = lv.at(-1), mid = lv.length > 1 ? lv[0] : null, t = M.find('turbine');
    const drum = (a, b, y, r, f) => { s.revolve(half(r, a, b, r * 0.5, 5), f, { o: [0, y + r + 10, z + r + 16], axis: 'x', n: 28 }); for (const q of [0.2, 0.8]) s.box([a + (b - a) * q - 6, y, z + 16], [a + (b - a) * q + 6, y + r + 2, z + 16 + 2 * r], C.navy); for (const q of [0.35, 0.65]) s.revolve(ring(r - 1, r + 1.5, -2, 2), C.steel, { o: [a + (b - a) * q, y + r + 10, z + r + 16], axis: 'x', n: 28 }); };
    if (deck && t) {
      const a = x0 + T + 22, b = Math.min(a + 170, x1 - 120);
      // Prawdziwy osuszacz stoi pod turbina niskoprezna, wiec drugiego nie trzeba.
      if (b - a > 90 && !M.find('low_turbine')) { drum(a, b, deck, 21, C.clad); s.tube(path([[a + 40, deck + 52, z + 37], [a + 40, deck + 84, z + 37], [t.x0 + 30, deck + 84, z + 37], [t.x0 + 30, deck + 84, -34], [t.x0 + 30, t.cy + 20, -20]], 10), 5.5, C.clad, { n: 10 }); }
      for (let k = 0; k < 5; k++) { const x = x1 - T - 26 - k * 21; s.box([x - 9, deck, z + 6], [x + 9, deck + 46, z + 24], C.machine, { bevel: 1.5 }); s.box([x - 5, deck + 30, z + 24], [x + 5, deck + 40, z + 24.8], k % 2 ? paint(0x57d28a, { glow: 0.12 }) : C.black); }
      person(c, x0 + wide * 0.62, deck, -78, 0.4); person(c, x0 + wide * 0.67, deck, -84, 2.4, C.navy);
    }
    if (mid !== null) { for (let k = 0; k < 2; k++) { const a = x0 + 40 + k * 170; if (a + 140 < x1 - 30) drum(a, a + 140, mid, 17, k ? C.motor : C.clad); } person(c, x0 + 40, mid, -52, 1.2); }
    // Rozdzielnia na parterze.
    const up = mid ?? deck ?? hall.top, n = Math.floor((wide - 130) / 26);
    if (up > 60) { for (let k = 0; k < n; k++) { const x = x0 + 40 + k * 26; s.box([x - 11, 1.6, z + 6], [x + 11, 52, z + 28], k % 5 === 4 ? C.navy : C.machine, { bevel: 1.5 }); if (k % 5 !== 4) s.box([x - 6, 34, z + 28], [x + 6, 44, z + 28.7], C.black); }
      s.box([x0 + 30, 62, z + 10], [x1 - 60, 66, z + 24], C.steel); person(c, x0 + wide * 0.35, 1.6, -70, -0.6); person(c, x1 - 110, 1.6, -96, 2.2, C.navy);
      for (const [k, x] of [[0, x0 + 46], [1, x0 + 88]]) { const o = [x, 1.6, -58]; if (![...M.all('diesel'), ...c.sets].some(i => x > i.x0 - 26 && x < i.x1 + 26)) { s.revolve(half(17, 0, Math.min(86, up * 0.6), 10, 4), k ? C.navy : C.clad, { o, n: 24 }); } } }
    // Schody miedzy poziomami przy scianie szczytowej.
    let y0 = 1.6; for (const y1 of lv) { const n = Math.round((y1 - y0) / 9), x = x1 - T - 20, len = Math.min(2 * D - 80, (y1 - y0) * 1.1), za = -D + 40; for (let k = 0; k < n; k++) s.box([x - 9, y0 + (y1 - y0) * (k + 1) / n - 2, za + len * k / n], [x + 9, y0 + (y1 - y0) * (k + 1) / n, za + len * (k + 1) / n + 1], w(C.frame, G.walls)); for (const e of [-9, 9]) { s.bar([x + e, y0 + 2, za], [x + e, y1, za + len], 2, w(C.rail, G.walls), 5); s.bar([x + e, y0 + 14, za], [x + e, y1 + 12, za + len], 1.2, w(C.rail, G.walls)); } y0 = y1; }
  }
  const b = c.houses.find(h => h.kind === 'reactor');
  if (b) {
    const op = b.levels.filter(l => l.hole).map(l => l.y).sort((p, q) => q - p)[0] ?? b.levels[0]?.y ?? 1.6, z = -b.D + c.T, on = x => { const u = c.body?.raised(x); return u ? M.find('vessel').y1 + u : op; };
    for (let k = 0; k < 4; k++) s.box([b.x0 + 40 + k * 34, op, z + 8], [b.x0 + 66 + k * 34, op + 40, z + 34], k % 2 ? C.machine : C.navy, { bevel: 2 });
    if (b.x1 - b.x0 > 220) { person(c, b.x0 + 70, op, z + 70, 0.5); person(c, b.x1 - 90, on(b.x1 - 90), z + 56, 2.6, C.navy); person(c, b.x1 - 70, on(b.x1 - 70), z + 66, -2); s.revolve(half(20, 0, 52, 8, 4), C.yellow, { o: [b.x1 - 50, on(b.x1 - 50), z + 40], n: 28 }); }
    person(c, b.x0 + 60, 1.6, -30, 0.8);
  }
  for (const h of c.houses) if (h.kind === 'annex' && !h.low) { person(c, h.x0 + 30, 1.6, -30, 0.7); for (let k = 0; k < 3; k++) s.box([h.x0 + 26 + k * 24, 1.6, -h.D + 20], [h.x0 + 46 + k * 24, 50, -h.D + 40], C.machine, { bevel: 1.5 }); }
  const con = !c.boxed && !M.hull && M.find('containment');
  if (con) {
    // Zbiorniki wody pod cisnieniem i wentylacja w glebi obudowy.
    const base = con.y0 + 15;
    for (const a of [-1.95, -1.2]) { const r = con.hw * 0.72, x = con.cx + r * Math.cos(a), z = r * Math.sin(a), h = 150; s.revolve(half(30, 0, h, 24, 7), w(C.white.k ? paint(0xcfd6d8, { rough: 0.45, metal: 0.2, tex: TEX.steel }) : C.clad, G.containment), { o: [x, base + 96, z], n: 32 }); for (let k = 0; k < 3; k++) { const q = TAU * k / 3; s.bar([x + 24 * Math.cos(q), base, z + 24 * Math.sin(q)], [x + 24 * Math.cos(q), base + 110, z + 24 * Math.sin(q)], 6, C.frame); } }
    person(c, con.cx - con.hw * 0.42, con.y0 + (con.y1 - con.y0) * 0.5, -con.hw * 0.78, 0.2);
  }
}

/** Gruz, ktory pokaze sie dopiero po wybuchu; w RBMK takze grafit i kawalki kanalow z paliwem. */
function ruins(c) {
  const { M } = c, con = !M.hull && M.find('containment'), v = M.find('vessel'), grey = C.concrete, red = paint(0xa81f04, { rough: 0.8, tex: TEX.graphite, glow: 0.95 }), coal = paint(0x26282b, { rough: 0.85, tex: TEX.graphite });
  if (con) {
    rubble(c, WRECK.dome, [con.cx, con.y1 - 20, 0], con.hw * 0.7, [[grey, 46, [15, 9, 12], { near: 50, far: 460, hop: 130 }], [C.steel, 12, [26, 3, 7], { near: 60, far: 420, hop: 150 }]], 51);
    // Czesc betonu spada w glab obudowy.
    const r = random(53); for (let k = 0; k < 22; k++) { const q = (con.hw - 34) * Math.sqrt(r()), a = r() * TAU, s = 8 + r() * 13, mid = [con.cx + q * Math.cos(a) * 0.8, con.y1 - 30, q * Math.sin(a) * 0.8]; c.s.with({ wreck: WRECK.dome, hidden: true, mid, land: [con.cx + q * Math.cos(a), (c.well?.top ?? con.y0 + 16) + s * 0.3, q * Math.sin(a)], axis: [Math.cos(a * 3), Math.sin(a * 3)], turn: r() * 6, hop: 30, T: 1 + r() * 0.7, wait: r() * 0.2 }, () => c.s.box(mid.map((p, i) => p - s * [0.7, 0.35, 0.5][i]), mid.map((p, i) => p + s * [0.7, 0.35, 0.5][i]), grey, { bevel: 1.5 })); }
  }
  if (M.fuel === 'rbmk' && v) {
    const at = [v.cx, v.y1 - 26, 0], e = 0.5;
    rubble(c, WRECK.core, at, v.hw * 0.74, [[coal, 64, [13, 13, 16], { near: 40, far: 470, hop: 170, late: e, up: [9, 34], fast: [3, 19] }], [red, 26, [10, 10, 12], { near: 40, far: 430, hop: 190, late: e, up: [9, 36], fast: [3, 17] }], [red, 24, [28, 3, 3], { near: 40, far: 470, hop: 180, late: e, up: [9, 32], fast: [3, 15] }], [C.steel, 22, [34, 4, 4], { near: 40, far: 430, hop: 160, late: e, up: [7, 26], fast: [3, 13] }], [grey, 34, [17, 9, 13], { near: 40, far: 430, hop: 140, late: e, up: [6, 24], fast: [3, 13] }]], 61);
    // Pierwszy wybuch, parowy, wyrywa razem z pokrywa rury kanalow i ich czapki.
    rubble(c, WRECK.roof, [v.cx, v.y1 + 18, 0], v.hw * 0.8, [[C.steel, 20, [52, 5, 5], { near: 40, far: 400, hop: 210, late: 0.25, up: [15, 30], fast: [2, 9] }], [C.clad, 24, [12, 12, 12], { near: 40, far: 430, hop: 220, late: 0.25, up: [16, 34], fast: [2, 12] }]], 71);
    // Reszta grafitu i kanalow osuwa sie na dno szybu.
    const r = random(67), low = c.body?.bed ?? v.y0 + (v.y1 - v.y0) * 0.24, R = c.body?.R ?? v.hw - 22;
    for (let k = 0; k < 74; k++) {
      const q = R * Math.sqrt(r()), a = r() * TAU, x = v.cx + q * Math.cos(a), z = q * Math.sin(a), u = r(), rod = u < 0.26, f = rod ? (r() < 0.45 ? red : C.steel) : u < 0.42 ? red : coal, h = rod ? [17 + 9 * r(), 1.7, 1.7] : [6, 6, 8].map(p => p * (0.7 + 0.6 * r())), mid = [v.cx + (x - v.cx) * 0.8, v.y1 - 60 - r() * 60, z * 0.8];
      c.s.with({ wreck: WRECK.core, hidden: true, whole: true, mid, land: [x, low + 14 * r() * (1.4 - q / R), z], axis: [Math.cos(a * 3), Math.sin(a * 3)], turn: 2 + r() * 5, hop: 26, T: 0.8 + r() * 0.6, wait: 0.1 + r() * 0.7 }, () => c.s.box(mid.map((p, i) => p - h[i]), mid.map((p, i) => p + h[i]), w(f, G.vessel), { bevel: rod ? 0.5 : 1.4 }));
    }
  }
}

/** Ludzie, auta i zycie na zewnatrz dokladane na koncu, gdy wiadomo, gdzie jest miejsce. */
function life(c) { c.later?.forEach(f => f()); }

// ---- Rury ------------------------------------------------------------------------------------------------------

const COAT = {
  main: C.clad, exhaust: C.clad, bleed: C.clad, cross: C.clad, bypass: C.clad, relief: C.clad, surge: C.steel, hot_leg: C.steel, cold_leg: C.steel,
  feed: C.feed, hot: paint(0x4f86a8, { rough: 0.42, metal: 0.25, tex: TEX.steel }), cold: paint(0x3f7396, { rough: 0.42, metal: 0.25, tex: TEX.steel }),
  injection: paint(0x9aa7ad, { rough: 0.4, metal: 0.35, tex: TEX.steel }),
};
// Jeden pas to para swieza albo zuzyta, dwa: para miedzy turbinami, a z pomaranczowym: upust.
const BAND = { main: [C.red], cross: [C.red, C.clad, C.red], bleed: [C.red, C.orange], bypass: [C.red], exhaust: [C.red], relief: [C.red, C.yellow], feed: [C.white, C.motor], hot: [C.white, C.red], cold: [C.white, C.navy], injection: [C.red, C.white], hot_leg: [C.red], cold_leg: [C.navy], surge: [C.orange] };
const flat = f => ({ ...f, k: [f.k[0], f.k[1], TEX.smooth, f.k[3]] });

function pipes(c) {
  const { M, s } = c, deep = dodge(M);
  M.pipes.forEach((p, n) => {
    // Gdzie rury sie krzyzuja, jedna schodzi lukiem za druga (`dodge`), a droga jest liczona na plasko, tak jak mierzy ja model.
    const r = p.w / 2, pts = p.pts.map(q => [q[0], q[1], 0]);
    // Rura siega w glab scian obu przylaczy.
    const dir = (a, b) => vec.unit(vec.sub(a, b)), [n0, n1] = p.necks;
    pts[0] = vec.add(pts[0], dir(pts[0], pts[1]), n0 + 0.01); const z = pts.length - 1; pts[z] = vec.add(pts[z], dir(pts[z], pts[z - 1]), n1 + 0.01);
    const flatWay = path(pts, p.w, { arcs: 6, step: 40 }), way = dip(flatWay, deep[n], n0 + 3, flatWay.flat - n1 - 3), k = p.len / Math.max(1, way.flat - n0 - n1), coat = COAT[p.role] ?? C.steel, wall = r + 2.6;
    way.s = way.s.map(v => (v - n0) * k);
    s.tube(way, wall, w(coat, G.pipes), { n: p.w > 30 ? 28 : 18 });
    // Kolnierze i barwne opaski na prostych odcinkach. Krotka rura dostaje opaske tam, gdzie ma najdluzsza prosta.
    const mark = (at, t) => (BAND[p.role] ?? [C.navy]).forEach((f, e) => s.cyl(vec.add(at, t, e * 5 - 2.4), vec.add(at, t, e * 5 + 2.4), wall + 0.7, w(flat(f), G.pipes), { n: 20 }));
    let marked = false;
    for (let j = 0, last = 0; j + 1 < way.p.length; j++) {
      const a = way.p[j], b = way.p[j + 1], L = vec.len(vec.sub(b, a)), t = way.t[j];
      if (L < 26 || vec.dot(t, way.t[j + 1]) < 0.999) continue;
      const mid = vec.add(a, t, L / 2), i = last++;
      if (way.s[j] < 4 || way.s[j + 1] > p.len - 4) continue;
      if (i % 2) for (const e of [-1, 1]) s.cyl(vec.add(mid, t, e * 2.6 - 2), vec.add(mid, t, e * 2.6 + 2), wall + 4, w(C.steel, G.pipes), { n: 20 });
      else { mark(mid, t); marked = true; }
    }
    if (!marked) {
      let best = 18, at; way.p.forEach((a, j) => { const b = way.p[j + 1]; if (!b || vec.dot(way.t[j], way.t[j + 1]) < 0.999) return; const lo = Math.max(0, way.s[j]), hi = Math.min(p.len, way.s[j + 1]), L = vec.len(vec.sub(b, a)); if (hi - lo > best) { best = hi - lo; at = [vec.add(a, way.t[j], L * (lo + 0.3 * (hi - lo) - way.s[j]) / (way.s[j + 1] - way.s[j])), way.t[j]]; } });
      if (at) mark(...at);
    }
    c.ribbons.push({ way, half: r - 0.2, at: p.at, len: p.len, group: G.pipes, id: p.id, order: p.w });
    // Estakada pod rura, ktora idzie na dworze wysoko nad ziemia.
    p.pts.forEach((a, j) => {
      const b = p.pts[j + 1]; if (!b || Math.abs(a[1] - b[1]) > 1) return;
      const lo = Math.min(a[0], b[0]) + 14, hi = Math.max(a[0], b[0]) - 14, m = Math.max(1, Math.round((hi - lo) / 130));
      for (let q = 0; q < m; q++) {
        const x = lo + (hi - lo) * (q + 0.5) / m, base = c.under(x, a[1]), top = a[1] - wall;
        if (hi - lo < 40 || c.inside(x) || top - base < 26 || M.hull || M.engine || M.items.some(i => x > i.x0 - 14 && x < i.x1 + 14 && ['containment', 'tower'].includes(i.kind))) continue;
        if (M.pipes.some(o => o !== p && o.pts.some((u, v) => o.pts[v + 1] && Math.abs(u[0] - o.pts[v + 1][0]) < 1 && Math.abs(u[0] - x) < 24))) continue;
        const z = wall + 12; stand(c, x - 9, x + 9, -z, z, top - 5, base, C.frame, 5); s.box([x - 12, top - 5, -z - 5], [x + 12, top, z + 5], w(C.frame, G.gear));
      }
    });
  });
  tees(c, p => COAT[p.role] ?? C.steel);
  // Kanaly wewnatrz wymiennikow: tez wstegi, ale predkosc i cieplo biora od rur, ktore do nich wchodza.
  for (const i of M.items) i.ducts.forEach(d => {
    const pts = d.pts.map(p => [...p, 0]), way = path(pts, d.w, { arcs: 5, step: 40, arc: pts.length > 3 ? Math.min(...pts.slice(1).map((p, k) => vec.len(vec.sub(p, pts[k])))) / 2 : undefined }), slot = c.records + c.used++ * 12;
    if (d.w < 13) s.tube(way, d.w / 2 + 1.1, w(C.tube, G.gear), { n: 10 });
    c.ribbons.push({ way, half: d.w / 2 - (d.w < 13 ? 0.6 : 0), at: slot, len: way.flat, group: G.gear, duct: { item: i, ...d }, order: d.w < 13 ? 3 : 1, flat: d.w >= 13 });
  });
}

// ---- Okret i statek --------------------------------------------------------------------------------------------

function drum(c, i) {
  const o = [0, i.cy, 0], R = i.hh, T = 16, g = G.containment;
  const into = [[0, i.x0 + T], [R - T, i.x0 + T], [R - T, i.x1 - T], [0, i.x1 - T]], set = new Set(into);
  c.s.revolve([[0, i.x0], [R, i.x0], [R, i.x1], [0, i.x1], ...[...into].reverse()], w(C.vessel, g), { o, axis: 'x', n: 80, step: 40, paints: (k, a, b) => set.has(a) && set.has(b) ? w(C.machine, g) : w(C.vessel, g) });
  c.water({ shape: 2, x: i.cx, y0: i.y0 + T, y1: i.y1 - T, R: i.hw - T, D: R - T, r: 0, at: i.at, group: g });
  for (let k = 0; k < 4; k++) c.lamp([i.x0 + (i.x1 - i.x0) * (k + 0.5) / 4, i.y1 - 60, -R * 0.55], 380, [0.6, 0.53, 0.4], w(C.lit, g));
}
/** Poklady okretu: dolny pod skraplaczem i gorny pod turbina, z otworem na rure do skraplacza. */
function decks(c) {
  const { M } = c, h = M.hull, con = M.find('containment'), x0 = con ? con.x1 + 4 : h.x0, low = Math.min(...M.all('diesel', 'condenser').map(i => i.y0), 60) - 3, t = M.all(...SHAFT);
  c.decks = [[x0, h.x1 - 10, low]]; const y = Math.min(...t.map(i => i.y0)) - 12;
  if (t.length && y > low + 60) { const down = M.pipes.filter(p => p.pts.some(q => q[1] < y - 20) && p.pts.some(q => q[1] > y - 20) && p.w > 40).map(p => { const q = p.pts.find((v, k) => k && Math.abs(v[0] - p.pts[k - 1][0]) < 1) ?? p.pts[0]; return [q[0] - p.w / 2 - 14, q[0] + p.w / 2 + 14]; }).sort((a, b) => a[0] - b[0]); let a = x0; for (const [p, q] of [...down, [h.x1 - 10, 0]]) { if (p - a > 20) c.decks.push([a, p, y]); a = Math.max(a, q); } }
  for (const [a, b, q] of c.decks) c.slabs.push({ x0: a, x1: b, y: q });
}
function boat(c) {
  const { M, s } = c, h = M.hull, R = (h.y1 - h.y0) / 2, y = (h.y0 + h.y1) / 2, g = G.walls, o = [0, y, 0], T = 14, L = h.x1 - h.x0, nose = R * 1.5, tail = R * 1.9;
  const wall = d => { const p = []; for (let k = 0; k <= 10; k++) { const a = Math.PI / 2 * k / 10; p.push([(R - d) * Math.sin(a), h.x0 - (nose - d) * Math.cos(a)]); } for (let k = 0; k <= 14; k++) { const t = k / 14; p.push([(R - d) * (1 - t ** 1.7 * 0.93), h.x1 + (tail - d) * t]); } p.push([0, h.x1 + tail - d]); return p; };
  const a = wall(0), b = wall(T), set = new Set(b), f = w(paint(0x2f3a42, { rough: 0.6, metal: 0.2, tex: TEX.steel }), g), q = w(paint(0xb9c2bd, { rough: 0.6, tex: TEX.steel }), g), red = w(paint(0x7a2b24, { rough: 0.65, tex: TEX.steel }), g);
  s.revolve([...a, ...[...b].reverse()], f, { o, axis: 'x', n: 88, step: 60, paints: (k, u, v) => set.has(u) && set.has(v) ? q : f });
  for (let x = h.x0; x <= h.x1; x += 90) s.revolve(ring(R - T - 12, R - T + 1, x - 3, x + 3), w(C.frame, g), { o, axis: 'x', n: 72 });
  // Kiosk, stery i sruba.
  const kx = h.x0 + L * 0.2, sail = [[-120, 0], [-108, 26], [60, 30], [130, 0], [60, -30], [-108, -26]].map(p => [kx + p[0], p[1]]);
  column(s, sail, y + R - 8, y + R + 120, f, 50); for (const x of [-30, 0, 24]) s.cyl([kx + x, y + R + 118, 0], [kx + x, y + R + 118 + 46 + x * 0.6, 0], 4, w(C.steel, g), { n: 10 });
  // Stery i sruba znikaja razem z tym, co je trzyma.
  const off = { whole: true, edge: -18, host: g };
  s.with(off, () => s.box([kx - 60, y + R + 70, -110], [kx, y + R + 76, 110], f, { bevel: 2 }));
  const xe = h.x1 + tail; for (const e of [[0, 1], [0, -1], [1, 0], [-1, 0]]) { const u = e[0] ? 'z' : 'y', k = e[0] || e[1]; const at = (x, v, n) => u === 'y' ? [x, y + v * k, n] : [x, y + n, v * k]; s.with(off, () => s.box(at(xe - 230, 60, -5), at(xe - 130, R * 0.86, 5), f, { bevel: 3 })); }
  c.m.aim(0, y, 0, c.drive(S => S[6] % TAU)); c.m.with(off, () => { c.m.cyl([xe - 30, y, 0], [xe + 26, y, 0], 24, C.copper, { n: 24, r1: 10 });
  for (let k = 0; k < 7; k++) { const t = TAU * k / 7, p = (r, x, d) => [xe - 6 + x, y + r * Math.cos(t + d), r * Math.sin(t + d)]; let l = null; for (let j = 0; j <= 5; j++) { const r = 18 + 118 * j / 5, e = p(r, 10 - 14 * (j / 5), 0.5 * (j / 5) ** 1.5); if (l) c.m.bar(l, e, 34 - 3 * j, C.copper, 3); l = e; } } });
  for (let k = 0; k < 6; k++) { const x = h.x0 + L * (k + 0.5) / 6; c.lamp([x, y + Math.sqrt((R - T) ** 2 - (R * 0.42 + 8) ** 2) - 13, -R * 0.42], 460, [0.55, 0.5, 0.4], w(C.lit, g)); }
  for (const [p, r, v] of c.decks) { const z = Math.sqrt(Math.max(0, (R - T) ** 2 - Math.max((v - y) ** 2, (v - 7 - y) ** 2))) - 2; s.box([p, v - 7, -z], [r, v, z], w(C.frame, G.floor), { step: 50, paints: { 3: w(C.floor, G.floor) } }); }
}
function cradle(c) {
  const { M, s } = c;
  for (const i of M.all('tank', 'reflector', 'nozzle')) { const x = i.kind === 'nozzle' ? i.x0 + 60 : i.cx, r = i.kind === 'nozzle' ? i.hh * 0.6 : i.hh; for (const e of i.kind === 'tank' ? [-0.55, 0.55] : [0]) { const X = x + e * i.hw; s.prism([[-r * 0.7, 0], [r * 0.7, 0], [r * 0.62, i.cy - r * 0.78], [r * 0.35, i.cy - r * 0.96], [0, i.cy - r - 2], [-r * 0.35, i.cy - r * 0.96], [-r * 0.62, i.cy - r * 0.78]].map(p => [p[0], p[1]]), X - 7, X + 7, C.black, { axis: 'x' }); } }
  // Kratownica laczaca zbiornik z silnikiem.
  const t = M.find('tank'), f = M.find('reflector'); if (t && f) for (let k = 0; k < 8; k++) { const a = TAU * k / 8, b = TAU * (k + 0.5) / 8; s.cyl([t.x1 - 60, t.cy + t.hh * 0.9 * Math.cos(a), t.hh * 0.9 * Math.sin(a)], [f.x0 + 6, f.cy + f.hh * 0.9 * Math.cos(b), f.hh * 0.9 * Math.sin(b)], 4, k > 3 ? C.clad : w(C.clad, G.gear), { n: 8 }); }
}
