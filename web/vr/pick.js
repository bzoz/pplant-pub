// Co wskazuje promien albo palec. Elementy sa proste, wiec wystarcza ich prostopadlosciany w ukladzie makiety.
import { GROUP } from './solid.js';
import { shared } from './look.js';

const DEEP = { condenser: 88, exchanger: 62, diesel: 28, store: 105, crane: 130, turbine: 0, supply: 30 };
const BOWL = ['containment', 'vessel', 'pool', 'boiler', 'tower', 'store', 'tank'];
const group = k => ({ containment: GROUP.containment, vessel: GROUP.vessel, core: GROUP.vessel, lid: GROUP.vessel, pool: GROUP.vessel, store: GROUP.vessel, tank: GROUP.vessel, shield: GROUP.vessel, reflector: GROUP.vessel, crane: GROUP.none, diesel: GROUP.none, supply: GROUP.none, yard: GROUP.none, battery: GROUP.none, filter: GROUP.none }[k] ?? GROUP.gear);
const HOUSE = { hall: 'Hala maszyn', reactor: 'Budynek reaktora', annex: 'Budynek pomocniczy' };

export function targets(c) {
  const M = c.M, l = [];
  for (const i of M.items) {
    const z = i.kind === 'pump' ? [-76, 16] : ['valve', 'relief', 'joint'].includes(i.kind) ? [-26, 14] : i.kind === 'yard' ? [-86, 40] : i.kind === 'pool' ? [-Math.max(90, i.hw * 0.95), Math.max(90, i.hw * 0.95)] : (d => [-d, d])(i.reach || DEEP[i.kind] || i.deep || (['turbine', 'generator', 'nozzle', 'turbopump', 'tank', 'shield', 'reflector'].includes(i.kind) || (i.kind === 'containment' && M.hull) || (i.kind === 'core' && M.engine) ? i.hh : i.hw));
    const up = i.kind === 'containment' && !M.hull ? c.domeRise(i) : 0;
    l.push({ id: i.id, kind: i.kind, group: group(i.kind), bowl: BOWL.includes(i.kind), lo: [i.x0, i.y0, z[0]], hi: [i.x1, i.y1 + up, z[1]] });
  }
  if (c.body) l.push(...c.body.hits);
  l.push(...c.hits); for (const q of c.sets) l.push({ id: q.id, kind: q.kind, group: GROUP.none, lo: [q.x0, q.y0, q.span[0]], hi: [q.x1, q.y1, q.span[1]] });
  for (const p of M.pipes) for (let k = 0; k + 1 < p.pts.length; k++) { const [a, b] = [p.pts[k], p.pts[k + 1]], r = p.w / 2 + 5; l.push({ id: p.id, pipe: p, group: GROUP.pipes, lo: [Math.min(a[0], b[0]) - r, Math.min(a[1], b[1]) - r, -r], hi: [Math.max(a[0], b[0]) + r, Math.max(a[1], b[1]) + r, r] }); }
  for (const h of c.houses) l.push({ id: null, name: HOUSE[h.kind], group: GROUP.walls, house: true, lo: [h.x0, h.low ?? 0, -h.D], hi: [h.x1, h.top, h.D] });
  if (M.hull) l.push({ id: null, name: 'Kadłub', group: GROUP.walls, house: true, lo: [M.hull.x0, M.hull.y0, -(M.hull.y1 - M.hull.y0) / 2], hi: [M.hull.x1, M.hull.y1, (M.hull.y1 - M.hull.y0) / 2] });
  for (const t of l) t.size = (t.hi[0] - t.lo[0]) * (t.hi[1] - t.lo[1]) * (t.hi[2] - t.lo[2]);
  return l;
}

/** Najblizszy element na promieniu `o` + t `d` (uklad makiety). */
export function pick(list, o, d) {
  let best = null;
  for (const q of list) {
    const cut = shared.uCut.value[q.group], open = cut < q.hi[2] - 1, hi = [q.hi[0], q.hi[1], Math.min(q.hi[2], cut)];
    if (hi[2] <= q.lo[2] || (q.house && open)) continue;
    let a = 0, b = 1e9;
    for (let k = 0; k < 3; k++) { const u = (q.lo[k] - o[k]) / (d[k] || 1e-9), v = (hi[k] - o[k]) / (d[k] || 1e-9); a = Math.max(a, Math.min(u, v)); b = Math.min(b, Math.max(u, v)); }
    if (a > b || b <= 0) continue;
    // W otwartym naczyniu trafia sie dopiero w jego tylna sciane, a po drodze w to, co jest w srodku.
    const t = q.bowl && open ? b - 0.02 * (b - a) : a;
    if (!best || t < best.t - 4 || (Math.abs(t - best.t) <= 4 && q.size < best.q.size)) best = { q, t };
  }
  return best && { target: best.q, t: best.t, at: o.map((v, k) => v + d[k] * best.t) };
}
/** Najmniejszy element, w ktorym jest koniec palca. */
export function touch(list, p) {
  let best = null;
  for (const q of list) { const cut = shared.uCut.value[q.group]; if (q.house || p[2] > Math.min(q.hi[2], cut) + 6 || p[2] < q.lo[2]) continue; if (p[0] < q.lo[0] || p[0] > q.hi[0] || p[1] < q.lo[1] || p[1] > q.hi[1]) continue; if (!best || q.size < best.size) best = q; }
  return best && { target: best, t: 0, at: [...p] };
}
