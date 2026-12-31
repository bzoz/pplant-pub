// Wymiana paliwa w 3D, ta sama co na schemacie (`src/scene_refuel.rs`): szyb i kanal nad reaktorem, basen ze stojakami, suwnica albo maszyna
// przeladunkowa, kasety, pojemniki, dostawa i plac. Miejsca sa z ukladu (`L.hala.site`), a polozenia z konca stanu (`src/vr_hall.rs`), wiec kazda rzecz
// jest tu tam, gdzie na schemacie, w tej samej chwili. To, co stoi w wodzie, jest zbudowane zaraz za plaszczyzna rysunku: widac je przez czolo wody.
import * as THREE from 'three';
import { Shader } from './tier.js';
import { FINISH } from './look.js';
import { own, HEAD } from './fluid.js';
import { GROUP as G, TEX, TAU, paint, w, ring } from './solid.js';
import { C, rail } from './parts.js';

const ZOLTY = paint(0xe8ae2c, { rough: 0.45 }), CIEMNY = paint(0x4a545e, { rough: 0.5, metal: 0.3 }), LINA = paint(0xc9d3de, { rough: 0.4, metal: 0.4 }), STAL = paint(0x9fb0cc, { rough: 0.4, metal: 0.5 }), BOR = paint(0x4faf8a, { rough: 0.5 }), STOJAK = paint(0x59657a, { rough: 0.5, metal: 0.3 }), POJEMNIK = paint(0xb9c3d3, { rough: 0.45 }), POKRYWA = paint(0x8c98a5, { rough: 0.4, metal: 0.3 }), ZEBRO = paint(0x8d9bb3, { rough: 0.5 }), KONTENER = paint(0x3f8a62, { rough: 0.5 }), RAMA = paint(0x59636e, { rough: 0.5, metal: 0.3 }), OPONA = paint(0x17191c, { rough: 0.9 }), RURA = paint(0xc9cfd6, { rough: 0.4, metal: 0.2 }), OPASKA = paint(0xb5483b, { rough: 0.5 }), GLEBIA = paint(0x141c26, { rough: 0.8 }), NISZA = paint(0x34486e, { rough: 0.85, tex: TEX.concrete }), SZYBA = paint(0xbfe6ff, { rough: 0.15, glow: 0.12 }), LAMPA = paint(0xd8f1ff, { rough: 0.4, glow: 0.7 }), PRET = { ...paint(0xffffff, { rough: 0.45 }), c: [255, 255, 255] }, TLO = { ...PRET, c: [150, 150, 150] };

/** Miary hali w ukladzie makiety; `null`, gdy na rysunku nie da sie wymieniac paliwa. */
export function miary(c) {
  const L = c.M.L, h = L.hala; if (!c.zgodna || !h?.site || !c.M.find('crane') || !c.M.find('store')) return null;
  const q = h.site, u = q.u, X = v => v * u - c.M.shift, Y = v => c.M.floor - v * u, para = l => l.map(X).sort((a, b) => a - b), crane = c.M.find('crane');
  const H = { at: h.at, u, X, Y, dx: v => v - c.M.shift, dy: v => c.M.floor - v, tube: q.tube, side: q.side, well: X(q.well), half: q.half * u, rim: Y(q.rim), water: Y(q.water), sill: Y(q.sill), flange: Y(q.flange), dno: Y(q.floor), core: q.core.map(Y), cavity: para(q.cavity), gate: para(q.gate), pool: para(q.pool), racks: q.racks.map(X), pit: X(q.pit), cask: q.cask * u, rod: q.rod * u, wide: Math.abs(X(q.racks[1]) - X(q.racks[0])), pitch: q.pitch * u, cell: q.cell * u, pads: q.pads.map(X), rail: crane, top: crane.y1, low: crane.y0,
    long: h.long * u, tall: h.tall * u, safe: h.safe, groups: h.groups, wheels: h.wheels, slab: h.slab, thick: h.wide, wide2D: q.water * u, k: Math.min(1.5, Math.max(0.7, u / 18)),
    parts: h.parts.map((p, n) => ({ ...p, n, half: p.half * u, tall: p.tall * u, y1: Y(p.seat - p.tall), y0: Y(p.seat) })), open: S => S[h.at] > 0.5 && S[h.at + 1] > 0.5 };
  // Polowa szerokosci kanalu, przez ktory plynie kaseta, i szybu w glab.
  H.kanal = Math.max(26, 2.4 * H.rod); H.wglab = Math.max(H.half + 26, ...H.parts.map(p => p.half + 14));
  /** Cztery liczby obok siebie: przesuniecie x i y, czy to widac, i czwarta: wypalenie albo koniec liny. */
  H.ruch = f => { while (c.drives.length % 4) c.drive(() => 0); const q = [0, 0, 1, 0], at = c.free + c.drives.length; c.drive(S => { f(S, q); return q[0]; }); for (const k of [1, 2, 3]) c.drive(() => q[k]); return at; };
  return H;
}
const rusza = (c, slot, kind = 5) => c.m.aim(0, 0, kind, slot);

/** Kaseta od gornej krawedzi `y`: prety, kratki, glowica i stopka. `slot` niesie jej przesuniecie i wypalenie. */
function kaseta(c, x, y, z, wide, long, slot) {
  const m = c.m, cap = 0.05 * long, y0 = y - long, n = 3, p = 2 * wide / n;
  rusza(c, slot, 6); m.box([x - wide * 0.8, y0 + cap, z - wide * 0.8], [x + wide * 0.8, y - cap, z + wide * 0.8], TLO);
  for (let k = 0; k < n; k++) { const e = -wide + p * (k + 0.5), t = 0.3 * p; for (const s of [-1, 1]) { m.box([x + e - t, y0 + cap, z + s * wide - (s > 0 ? 2 * t : 0)], [x + e + t, y - 1.4 * cap, z + s * wide + (s > 0 ? 0 : 2 * t)], PRET); m.box([x + s * wide - (s > 0 ? 2 * t : 0), y0 + cap, z + e - t], [x + s * wide + (s > 0 ? 0 : 2 * t), y - 1.4 * cap, z + e + t], PRET); } }
  rusza(c, slot); const t = Math.max(1, 0.018 * long) / 2; for (let k = 1; k < 5; k++) { const q = y - long * k / 5; m.box([x - wide - 0.3, q - t, z - wide - 0.3], [x + wide + 0.3, q + t, z + wide + 0.3], STAL); }
  m.box([x - wide, y - 1.5 * cap, z - wide], [x + wide, y - 0.6 * cap, z + wide], STAL); m.box([x - 0.45 * wide, y - 0.8 * cap, z - 0.45 * wide], [x + 0.45 * wide, y, z + 0.45 * wide], STAL); m.box([x - 0.7 * wide, y0, z - 0.7 * wide], [x + 0.7 * wide, y0 + cap, z + 0.7 * wide], STAL);
}
/** Znak promieniowania na boku pojemnika. */
function trojlist(m, x, y, z, r) {
  m.cyl([x, y, z], [x, y, z + 0.8], r, ZOLTY, { n: 24 });
  for (let n = 0; n < 3; n++) { const a = Math.PI / 2 + n * TAU / 3, p = d => [0.85 * r * Math.cos(a + d), 0.85 * r * Math.sin(a + d)], l = [[0, 0], p(-0.5), p(0), p(0.5)]; m.prism(l.map(q => [x + q[0], y + q[1]]), z + 0.8, z + 1.3, C.black); }
  m.cyl([x, y, z + 1.3], [x, y, z + 1.8], 0.26 * r, ZOLTY, { n: 14 });
}
/** Zamkniety pojemnik: walec z zebrami i pokrywa, spod na `y`. */
function pojemnik(c, h, x, y, z = 0) {
  const m = c.m, r = h.cask, t = h.tall, u = h.u, o = [x, y, z];
  m.revolve([[0, 0], [r * 0.96, 0], [r, u * 0.12], [r, t - 0.36 * u], [0, t - 0.36 * u]], POJEMNIK, { o, n: 40, step: 50 });
  for (let k = 0; k < 24; k++) { const a = TAU * (k + 0.5) / 24, p = [x + r * Math.cos(a), z + r * Math.sin(a)]; m.bar([p[0], y + 0.5 * u, p[1]], [p[0], y + t - 0.7 * u, p[1]], 1.8, ZEBRO); }
  m.revolve(ring(0, r + 0.06 * u, t - 0.36 * u, t + 0.1 * u), POKRYWA, { o, n: 40 });
  trojlist(m, x, y + t - 2.7 * u, z + r + 0.6, Math.min(0.38 * r, 0.7 * u));
}
/** Otwarty pojemnik w basenie: widac przegrody z borem i to, co w nich stoi. Zbudowany od plaszczyzny rysunku w glab. */
function otwarty(c, h, x, y, slot, kasety) {
  const m = c.m, r = h.cask, t = h.tall, b = 0.14 * r; rusza(c, slot);
  for (const e of [-1, 1]) m.box([x + e * r, y, -2 * r], [x + e * (r - b), y + t, 0.5], POJEMNIK); m.box([x - r, y, -2 * r], [x + r, y + t, -2 * r + b], POJEMNIK); m.box([x - r, y, -2 * r], [x + r, y + 0.35 * h.u, 0.5], POJEMNIK);
  for (let j = 0; j <= 4; j++) { const q = x + (j - 2) * h.cell; m.box([q - 0.035 * h.u, y + 0.35 * h.u, -2 * r + b], [q + 0.035 * h.u, y + t - 0.6 * h.u, 0.4], BOR); }
  kasety.forEach((k, j) => kaseta(c, x + (j - 1.5) * h.cell, y + (0.5 * h.u + h.long), 0.2 - 0.36 * h.cell, 0.36 * h.cell, h.long, k));
}

/** Czesci reaktora nad rdzeniem: na swoim miejscu, na haku albo na posadzce obok. */
function czesci(c, h) {
  const m = c.m, g = G.vessel;
  for (const p of h.parts) {
    const at = h.at + 16 + 4 * p.n, slot = p.slot = h.ruch((S, q) => { q[0] = h.dx(S[at]) - h.well; q[1] = h.dy(S[at + 1]) - p.y1; q[2] = p.kind === 'Head' || S[h.at] > 0.5 && (h.open(S) || p.kind === 'Shield' || p.kind === 'Hatch') ? 1 : 0; }), x = h.well;
    // Zawiesia widac tylko wtedy, gdy czesc wisi.
    const wisi = h.ruch((S, q) => { q[0] = h.dx(S[at]) - h.well; q[1] = h.dy(S[at + 1]) - p.y1; q[2] = S[at + 3]; }); rusza(c, wisi); for (const e of [-0.7, 0.7]) m.bar([x, p.y1 + 0.62 * h.u, 0], [x + e * p.half, p.y1 - 0.25 * h.u, 0], 1.6 * h.k, LINA);
    rusza(c, slot);
    if (p.kind === 'Shield' || p.kind === 'Hatch') { const one = 2 * p.half / 3; for (let j = 0; j < 3; j++) { const a = x - p.half + j * one; m.box([a + 0.7, p.y0, -p.half], [a + one - 0.7, p.y1, p.half], w(C.concrete, g), { step: 40 }); for (const d of [0.25, 0.75]) for (const z of [-0.6, -0.1]) m.box([a + d * one - 3, p.y1 - 1, z * p.half - 3], [a + d * one + 3, p.y1 + 3, z * p.half + 3], w(RAMA, g)); } }
    else if (p.kind === 'Guides') {
      // Wnetrze nad rdzeniem: trzy plyty, a miedzy nimi rury, w ktorych jezdza prety.
      for (const [a, b] of [[0, 0.11], [0.48, 0.55], [0.9, 1]]) m.revolve(ring(0, p.half, p.tall * (1 - b), p.tall * (1 - a)), w(C.steel, g), { o: [x, p.y0, 0], n: 40 });
      const n = Math.max(3, Math.round(2 * p.half / 11)), d = 2 * p.half / n; for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) { const e = -p.half + d * (i + 0.5), z = -p.half + d * (j + 0.5); if (z > 1 || Math.hypot(e, z) > p.half - 3) continue; m.cyl([x + e, p.y0 + 0.1 * p.tall, z - 1], [x + e, p.y0 + 0.9 * p.tall, z - 1], 0.24 * d, w(C.tube, G.none), { n: 8 }); }
    }
  }
  h.glowica = h.parts.find(p => p.kind === 'Head')?.slot;
}

/** Szyb nad reaktorem i kanal do basenu: betonowe koryto w obudowie, z brama po stronie basenu i wlazem w scianie obudowy. */
function szyb(c, h) {
  if (h.tube) return;
  const { s, m } = c, g = G.vessel, f = w(NISZA, g), [x0, x1] = h.cavity, zs = h.wglab, zc = h.kanal, con = c.M.find('containment'), v = c.M.find('vessel'), prawa = h.side > 0, T = 9, o = { step: 44 };
  const bok = prawa ? h.gate[1] : h.gate[0], brzeg = prawa ? x1 : x0;
  // Dno z otworem na zbiornik i sciany; od strony basenu zostaje przejscie szerokosci kanalu.
  c.plate(s, x0 - T, x1 + T, -zs - T, zs + T, h.flange - T, h.flange - 0.2, f, f, { x: v.cx, r: v.hw + 0.5 });
  s.box([x0 - T, h.flange, -zs - T], [x1 + T, h.rim, -zs], f, o); s.box([x0 - T, h.flange, zs], [x1 + T, h.rim, zs + T], f, o);
  for (const [a, b, kanal] of [[x0 - T, x0, !prawa], [x1, x1 + T, prawa]]) if (kanal) { s.box([a, h.flange, -zs], [b, h.sill - T, zs], f, o); for (const e of [-1, 1]) s.box([a, h.sill - T, e * zc], [b, h.rim, e * zs], f, o); } else s.box([a, h.flange, -zs], [b, h.rim, zs], f, o);
  const [k0, k1] = prawa ? [brzeg, bok] : [bok, brzeg]; s.box([k0, h.sill - T, -zc - T], [k1, h.sill, zc + T], f, o); for (const e of [-1, 1]) s.box([k0, h.sill, e * zc], [k1, h.rim, e * (zc + T)], f, o);
  // Szyb wisi na slupach od dna obudowy, a kanal dodatkowo na scianach, przez ktore przechodzi.
  const dno = con ? con.y0 + 14 : 0; for (const w0 of [x0 - T + 9, x1 + T - 9]) for (const z of [-zs, zs]) if (!con || Math.hypot(w0 - con.cx, z) < con.hw - 30) { const r = z > 0 && c.zgodna ? 5.5 : 9, po = r < 9 && c.M.items.find(i => i.kind === 'pump' && Math.abs(i.cx - w0) < 34), x = po ? w0 + Math.sign((x0 + x1) / 2 - w0) * (34 - Math.abs(po.cx - w0)) : w0; s.box([x - r, dno, z - r], [x + r, h.flange - T, z + r], w(C.concrete, g), { step: 40 }); } // Przednie sa wezsze, bo stoja miedzy pomostem a urzadzeniami, i nie zaslaniaja pompy.
  // Posadzka za szybem.
  const a = Math.min(k0, x0 - T), b = Math.max(k1, x1 + T), z1 = -zs - T, z0 = z1 - 44; s.box([a, h.rim - 4, z0], [b, h.rim, z1], w(C.floor, g), o); for (let x = a + 20; x < b - 10; x += 90) s.prism([[-z1, h.rim - 40], [-z1, h.rim - 4], [-z0 - 4, h.rim - 4]].map(([z, y]) => [z, y]), x - 3, x + 3, w(C.steel, g), { axis: 'x' });
  rail(c, h.rim, [[a, z0 + 4], [b, z0 + 4]], w(C.rail, g));
  // Woda: do tej samej wysokosci co na schemacie.
  const lustro = S => h.open(S) ? c.M.floor - (h.flange + (h.water - h.flange) * S[h.at + 3]) : 1e6, zalany = h.ruch((S, q) => { q[0] = S[h.at + 3] > 0.01 ? lustro(S) : 1e6; q[1] = 0.04; q[2] = 0.7 * S[h.at + 47]; q[3] = 0; });
  c.water({ shape: 1, x: (x0 + x1) / 2, y0: h.flange, y1: h.rim, R: (x1 - x0) / 2, D: zs, r: 0, at: zalany, group: g }); c.water({ shape: 1, x: (k0 + k1) / 2, y0: h.sill, y1: h.rim, R: (k1 - k0) / 2, D: zc, r: 0, at: zalany, group: g });
  // Zbiornik otwarty do gory ma lustro najwyzej przy kolnierzu.
  h.woda = i => h.ruch((S, q) => { for (let k = 0; k < 4; k++) q[k] = S[i.at + k]; if (h.open(S)) { q[0] = Math.max(q[0], c.M.floor - h.flange + 1); q[3] = 0; } });
  // Brama do basenu i wlaz w scianie obudowy.
  const xb = prawa ? h.pool[0] - h.thick / 2 : h.pool[1] + h.thick / 2, brama = h.ruch((S, q) => { q[1] = S[h.at + 2] > 0.5 ? 0.92 * (h.rim - h.sill) : 0; q[2] = 1; }); rusza(c, brama); m.box([xb - 4, h.sill, -zc], [xb + 4, h.rim + 4, -0.6], ZOLTY); m.box([xb - 7, h.rim + 4, -zc - 5], [xb + 7, h.rim + 9, -0.6], ZOLTY);
  if (con) {
    const zamek = h.ruch((S, q) => { q[2] = h.open(S) ? 0 : 1; }), x = prawa ? con.x1 - 16 : con.x0, e = prawa ? x + 14 : x - 5; rusza(c, zamek); m.box([e, h.sill + 6, -zc + 4], [e + 7, h.water, -0.6], ZOLTY); for (const y of [0.3, 0.7]) m.cyl([e - 3, h.sill + (h.water - h.sill) * y, -9], [e + 10, h.sill + (h.water - h.sill) * y, -9], 4, w(C.steel, G.none), { n: 12 });
    // Przez sciane kanal przechodzi dopiero, gdy reaktor jest otwarty.
    c.otwory.push({ x0: x - 1, x1: x + 17, y0: h.sill - T - 0.5, y1: h.rim + 1, z0: -zc - T, z1: zc + T, gdy: h.open });
    dach(c, h, con);
  }
}
/** Dach obudowy rozsuwa sie nad reaktorem, zeby siegnal tam hak; plyty leza obok. */
function dach(c, h, con) {
  const m = c.m, wide = h.half + 0.8 * h.u, tray = h.parts[0] ? h.X(h.parts[0].tray[0]) : h.well, a = Math.max(Math.min(h.well, tray) - wide, con.x0 + 26), b = Math.min(Math.max(h.well, tray) + wide, con.x1 - 26), Z = wide, y = con.y1, slot = h.ruch((S, q) => { q[2] = h.open(S) ? 1 : 0; });
  h.dach = { x0: a, x1: b, z: Z }; c.otwory.push({ x0: a - 1, x1: b + 1, y0: y - 20, y1: y + 0.8, z0: -Z - 1, z1: Z + 1, gdy: h.open }); rusza(c, slot);
  for (const x of [a - 4, b]) m.box([x, y - 18, -Z - 4], [x + 4, y + 3, Z + 4], w(ZOLTY, G.vessel)); for (const e of [-1, 1]) m.box([a - 4, y - 18, e > 0 ? Z : -Z - 4], [b + 4, y + 3, e > 0 ? Z + 4 : -Z], w(ZOLTY, G.vessel));
  const pol = (b - a) / 2; for (const [p, q] of [[Math.max(a - pol, con.x0 + 4), a - 5], [b + 5, Math.min(b + pol, con.x1 - 4)]]) if (q - p > 6) m.box([p, y + 1, -Z], [q, y + 11, Z], w(C.concrete, G.containment), { step: 50 });
}

/** Basen: sciany, lampy pod woda, stojaki, miejsce na pojemnik i kasety, ktore naprawde tam stoja. */
function basen(c, i) {
  const h = c.hala, { s, m } = c, g = G.vessel, D = 105, T = h.thick, f = w(C.concrete, g), wn = w(NISZA, g), [a, b] = h.pool, y0 = i.y0, dno = y0 + T, prawa = h.side > 0, zc = h.kanal, o = { step: 40 };
  s.box([i.x0, y0, -D - T], [i.x1, dno, D + T], f, { ...o, paints: { 3: wn } }); s.box([i.x0, dno, -D - T], [i.x1, i.y1, -D], f, { ...o, paints: { 5: wn } }); s.box([i.x0, dno, D], [i.x1, i.y1, D + T], f, { ...o, paints: { 4: wn } });
  for (const [x0, x1, blisko] of [[i.x0, a, prawa], [b, i.x1, !prawa]]) { const inn = x0 === i.x0 ? 1 : 0, q = { ...o, paints: { [inn]: wn } }; if (!blisko || h.tube) { s.box([x0, dno, -D], [x1, i.y1, D], f, q); continue; } s.box([x0, dno, -D], [x1, h.sill, D], f, q); for (const e of [-1, 1]) s.box([x0, h.sill, e * zc], [x1, i.y1, e * D], f, q); }
  rail(c, i.y1, [[i.x0 + 5, D + 5], [i.x0 + 5, -D - 5], [i.x1 - 5, -D - 5]], w(ZOLTY, g));
  const stan = h.ruch((S, q) => { q[0] = c.M.floor - h.water; q[1] = S[i.at + 1]; q[2] = Math.max(S[i.at + 2], 0.8 * S[h.at + 46]); q[3] = 0; });
  c.water({ shape: 1, x: (a + b) / 2, y0: dno, y1: i.y1 - 1, R: (b - a) / 2, D, r: 0, at: stan, group: g }); if (!h.tube) c.water({ shape: 1, x: prawa ? (i.x0 + a) / 2 : (b + i.x1) / 2, y0: h.sill, y1: i.y1 - 1, R: T / 2, D: zc, r: 0, at: h.ruch((S, q) => { q[0] = S[h.at + 2] > 0.5 ? c.M.floor - h.water : 1e6; q[1] = 0.04; q[2] = q[3] = 0; }), group: g });
  // Lampy pod woda wisza na scianach.
  const stojak = dno + 0.94 * h.long, yl = h.water - 0.32 * (h.water - stojak); for (const x of [a + 1, b - 5]) { s.box([x, yl - 12, -10], [x + 4, yl, -2], LAMPA); c.lamp([x + 2, yl, -20], 260, [0.35, 0.55, 0.75]); }
  h.racks.forEach((x, n) => {
    const bor = n < h.safe, e = bor ? 0.46 * h.wide : 0.5 * h.pitch, t = bor ? 1.6 : 0.8, q = bor ? BOR : STOJAK, z0 = -2 * e - 3;
    for (const d of [-e, e]) s.box([x + d - t, dno, z0], [x + d + t, stojak, 0.3], q, { step: 60 }); s.box([x - e, dno, z0 - 2 * t], [x + e, stojak, z0], q); s.box([x - e, dno, z0], [x + e, dno + 2.5, 0.3], q);
    kaseta(c, x, dno + h.long, 0.2 - h.rod, h.rod, h.long, h.ruch((S, v) => { const k = S[h.at + 60 + n]; v[2] = k > -0.5 ? 1 : 0; v[3] = k; }));
  });
  s.box([h.pit - h.cask - 3, dno, -2 * h.cask - 3], [h.pit + h.cask + 3, dno + 3, 0.3], STOJAK);
  const pudlo = h.ruch((S, q) => { q[1] = S[h.at + 33]; q[2] = S[h.at + 32]; }); otwarty(c, h, h.pit, dno + 3, pudlo, [0, 1, 2, 3].map(j => h.ruch((S, q) => { const k = S[h.at + 36 + j]; q[1] = S[h.at + 33]; q[2] = S[h.at + 32] > 0.5 && k > -0.5 ? 1 : 0; q[3] = k; })));
  const ziemia = c.under(i.cx, i.y0); if (i.y0 - ziemia > 3) for (let x = i.x0 + 16; x < i.x1; x += Math.max(60, (i.x1 - i.x0 - 32) / Math.max(1, Math.round((i.x1 - i.x0 - 32) / 150)) - 0.01)) for (const z of [-D + 6, D - 6]) s.box([x - 11, ziemia, z - 11], [x + 11, i.y0, z + 11], f, { step: 50 });
}

/** Tor: dwie zolte kratownice na wieszakach od dachu, a na nich wozek z lina i hakiem albo maszyna przeladunkowa. */
function suwnica(c, i) {
  const h = c.hala, { s, m } = c, k = h.k, Z = h.tube ? 2.2 * h.k * 15 : 17, H = i.y1 - i.y0, a = i.y1 - Math.max(4, 0.16 * H), b = i.y0 + Math.max(5, 0.2 * H), n = Math.max(1, Math.round((i.x1 - i.x0) / Math.max(20, 0.9 * H))), bay = (i.x1 - i.x0) / n; i.reach = Z + 20; h.tor = Z;
  for (const e of [-Z, Z]) {
    s.box([i.x0, a, e - 3], [i.x1, i.y1, e + 3], ZOLTY, { step: 120 }); s.box([i.x0, i.y0, e - 3], [i.x1, b, e + 3], ZOLTY, { step: 120 });
    for (let q = 0; q < n; q++) { const x = i.x0 + q * bay; s.bar([x, b, e], [x + bay / 2, a, e], 2.6, ZOLTY); s.bar([x + bay / 2, a, e], [x + bay, b, e], 2.6, ZOLTY); }
    for (const x of [i.x0, i.x1 - 8]) s.box([x, b, e - 4], [x + 8, b + 12, e + 4], RAMA);
  }
  wieszaki(c, i, h, Z); if (c.zgodna) przejazd(c, i, h, Z);
  // Wozek jedzie za hakiem.
  const woz = h.ruch((S, q) => { q[0] = h.dx(S[h.at + 6]); q[2] = S[h.at]; }), y = i.y1, cab = -h.side * 34 * k; rusza(c, woz);
  m.box([-27 * k, y + 4 * k, -Z - 6], [27 * k, y + 17 * k, Z + 6], ZOLTY); m.box([-20 * k, y + 17 * k, -12], [-2 * k, y + 25 * k, 12], CIEMNY); for (const d of [-19, 19]) for (const e of [-Z, Z]) m.cyl([d * k, y + 1 + 3.5 * k, e - 3], [d * k, y + 1 + 3.5 * k, e + 3], 4.5 * k, CIEMNY, { n: 14 });
  m.cyl([0, (i.y0 + i.y1) / 2, 3 - Z], [0, (i.y0 + i.y1) / 2, Z - 3], 8 * k, CIEMNY, { n: 18 }); for (const e of [-1, 1]) m.box([-3, (i.y0 + i.y1) / 2, e * (Z - 5) - 2], [3, y + 5 * k, e * (Z - 5) + 2], CIEMNY);
  m.box([cab - 11 * k, i.y0 - 22 * k, -11], [cab + 11 * k, i.y0 - 1, 11], ZOLTY); m.box([cab - 8 * k, i.y0 - 13 * k, 11], [cab + 8 * k, i.y0 - 4 * k, 11.8], SZYBA); for (const d of [-8, 8]) m.box([cab + d * k - 1.5, i.y0 - 2, -2], [cab + d * k + 1.5, y + 5 * k, 2], CIEMNY);
  if (h.tube) maszyna(c, i, h, woz); else hak(c, i, h);
}
/** Tor wychodzi z hali na plac przez wysokie wrota w scianie; bez nich suwnica i pojemnik przenikalyby przez mur. */
function przejazd(c, i, h, Z) {
  const { s } = c, dom = c.houses.find(q => q.kind === 'reactor'); if (!dom) return; const zp = Math.max(Z + 22, h.cask + 14), zt = -zp, y0 = h.rim + 6, y1 = Math.min(dom.top - 22, i.y1 + 30 * h.k), e = 7;
  for (const [x, jest] of [[dom.x0, i.x0 < dom.x0 - 40], [dom.x1 - c.T, i.x1 > dom.x1 + 40]]) { if (!jest) continue; const a = x - 2, b = x + c.T + 2; c.otwory.push({ x0: a + 0.5, x1: b - 0.5, y0, y1, z0: zt, z1: zp }); for (const d of [-1, 1]) { const f = w(RAMA, d > 0 ? G.walls : G.none), [p, q] = d > 0 ? [zp, zp + e] : [zt - e, zt]; s.box([a, y0 - e, p], [b, y1 + e, q], f, { step: 80 }); for (const y of [y0 - e, y1]) s.box([a, y, d > 0 ? 0 : zt], [b, y + e, d > 0 ? zp : 0], f, { step: 80 }); } }
}
/** Na czym wisi tor: na belkach dachu hali, a nad placem na wlasnych bramkach. */
function wieszaki(c, i, h, Z) {
  const { s } = c, dom = c.houses.find(q => q.kind === 'reactor'), e = Z + 13, wieszak = (x, gora) => { for (const d of [-1, 1]) { const f = d > 0 ? w(C.frame, G.walls) : C.frame; s.box([x - 3, i.y0 - 5, d * e - 3], [x + 3, gora, d * e + 3], f); s.box([x - 4, i.y0 - 6, Math.min(d * (Z - 3), d * (e + 3))], [x + 4, i.y0 - 0.2, Math.max(d * (Z - 3), d * (e + 3))], f); } };
  if (dom) for (const x of dom.xs ?? []) if (x > i.x0 + 6 && x < i.x1 - 6) wieszak(x, dom.top - 9 - (dom.chord ?? 14));
  // Zadaszenie toru na dworze: slupy z tylu i z przodu, przednie znikaja ze scianami.
  const A = dom && i.x0 < dom.x0 ? [i.x0 - 6, dom.x0 - 0.5] : null, B = dom && i.x1 > dom.x1 + 60 ? [dom.x1 + 0.5, i.x1 + 6] : null, D = 118, gora = i.y1 + 36;
  for (const q of dom ? [A, B] : [[i.x0 - 6, i.x1 + 6]]) { if (!q || q[1] - q[0] < 40) continue; const n = Math.max(1, Math.round((q[1] - q[0]) / 135));
    for (const d of [-1, 1]) s.box([q[0], gora, d > 0 ? 0 : -D - 14], [q[1], gora + 5, d > 0 ? D + 14 : 0], w(C.paleSiding, d > 0 ? G.walls : G.none), { step: 80 });
    for (let k = 0; k <= n; k++) { const x = q[0] + 14 + (q[1] - q[0] - 28) * k / n, y = c.under(x, 0); for (const d of [-1, 1]) { const f = w(C.frame, d > 0 ? G.walls : G.none); s.box([x - 6, y, d * D - 6], [x + 6, gora - 10, d * D + 6], f); s.box([x - 13, y, d * D - 13], [x + 13, y + 7, d * D + 13], w(C.concrete, d > 0 ? G.walls : G.none)); s.box([x - 4, gora - 10, d > 0 ? 0 : -D - 10], [x + 4, gora, d > 0 ? D + 10 : 0], f); s.bar([x, gora - 60, d * D], [x, gora - 8, d * (D - 52)], 4, f); } wieszak(x, gora - 9); }
    if (c.zgodna) lacznik(c, h, q, dom && q === B ? 1 : -1, D + 8, gora); }
}
/** Oslona toru nad placem: przedluzenie hali na slupach, dolem otwarte dla ciezarowek. Przednia sciana znika razem ze scianami hali. */
function lacznik(c, h, [x0, x1], strona, D, gora) {
  const { s } = c, y0 = Math.min(h.rim - 150, gora - 200), g = G.walls, blacha = w(C.blueSiding, g), rama = w(C.frame, g), T = 6, o = { step: 80 }, konc = strona < 0 ? [x0 - T, x0] : [x1, x1 + T], n = Math.max(2, Math.round((x1 - x0) / 92)), y1 = gora;
  for (const d of [-1, 1]) { const [a, b] = d > 0 ? [D, D + T] : [-D - T, -D]; s.box([x0, y0, a], [x1, y1, b], d > 0 ? blacha : w(C.blueSiding, G.none), o); s.box([x0, y0 - 8, a - 2], [x1, y0, b + 2], d > 0 ? rama : w(C.frame, G.none), o); for (let k = 0; k <= n; k++) { const x = x0 + 5 + (x1 - x0 - 10) * k / n; s.box([x - 4, y0, d > 0 ? b : a - 3], [x + 4, y1, d > 0 ? b + 3 : a], w(C.cream, d > 0 ? g : G.none), o); } }
  s.box([konc[0], y0, -D - T], [konc[1], y1, D + T], blacha, o); s.box([konc[0] - 2, y0 - 8, -D - T - 2], [konc[1] + 2, y0, D + T + 2], rama, o);
  // Pas okien pod dachem, jak w hali.
  for (let k = 0; k < n; k++) { const x = x0 + (x1 - x0) * (k + 0.5) / n, m = (x1 - x0) / n * 0.36; for (const d of [-1, 1]) { const f = d > 0 ? g : G.none; s.box([x - m, y1 - 84, d > 0 ? D - 1 : -D - T - 1], [x + m, y1 - 58, d > 0 ? D + T + 1 : -D + 1], w(C.glass, f)); s.box([x - m - 2, y1 - 86.5, d > 0 ? D + T : -D - T - 1.6], [x + m + 2, y1 - 84, d > 0 ? D + T + 1.6 : -D - T], w(C.frame, f)); s.box([x - m - 2, y1 - 58, d > 0 ? D + T : -D - T - 1.6], [x + m + 2, y1 - 55.5, d > 0 ? D + T + 1.6 : -D - T], w(C.frame, f)); } }
}
function hak(c, i, h) {
  const { m } = c, k = h.k, u = h.u, w_ = Math.min(9, Math.max(3, 0.3 * u)), gora = (i.y0 + i.y1) / 2;
  const lina = h.ruch((S, q) => { q[0] = h.dx(S[h.at + 4]); q[1] = gora; q[2] = S[h.at]; q[3] = h.dy(S[h.at + 5]) + 0.62 * u; }), hook = h.ruch((S, q) => { q[0] = h.dx(S[h.at + 4]); q[1] = h.dy(S[h.at + 5]); q[2] = S[h.at]; });
  rusza(c, lina, 7); for (const d of [-4 * k, 4 * k]) m.box([d - 0.8 * k, 0, -0.8 * k], [d + 0.8 * k, 1, 0.8 * k], LINA);
  rusza(c, hook); m.box([-w_, 0.4 * u, -0.7 * w_], [w_, 0.85 * u, 0.7 * w_], ZOLTY); for (const d of [-w_, w_]) m.bar([0.6 * d, 0.45 * u, 0], [0.7 * d, -0.05 * u, 0], 1.6 * k, STAL);
  const niesie = (rodzaj, f) => h.ruch((S, q) => { q[0] = h.dx(S[h.at + 4]); q[1] = h.dy(S[h.at + 5]); q[2] = S[h.at] > 0.5 && S[h.at + 7] > rodzaj - 0.5 && S[h.at + 7] < rodzaj + 0.5 ? 1 : 0; f?.(S, q); });
  kaseta(c, 0, 0, 0, h.rod, h.long, h.wiezie = niesie(2, (S, q) => { q[3] = S[h.at + 8]; }));
  rusza(c, niesie(3)); pojemnik(c, h, 0, -h.tall - 0.1 * u); const r = 0.8 * h.cask; for (const d of [-r, r]) m.bar([0, 0.62 * u, 0], [d, -0.3 * u, 0], 2 * k, LINA);
}
/** Maszyna przeladunkowa RBMK: gruba oslona, w ktorej kaseta jedzie nad hala. */
function maszyna(c, i, h, woz) {
  const { m } = c, u = h.u, r = h.rod + 0.32 * u, y = i.y0, stopa = y - h.long - 0.12 * u, b = h.rod + 2;
  rusza(c, woz); const t = r - b; for (const e of [-1, 1]) m.box([e > 0 ? b : -r, stopa, -r], [e > 0 ? r : -b, y, r * 0.55], RURA, { step: 60 }); m.box([-b, stopa, -r], [b, y, -b], RURA); m.box([-b, y - 0.8 * u, -b], [b, y, r * 0.55], RURA); m.box([-b, stopa, -b], [b, stopa + 0.5 * u, r * 0.55], RURA); m.box([-b, stopa + 0.5 * u, -b - 0.5], [b, y - 0.8 * u, -b], GLEBIA);
  m.box([-r - 4, stopa, -r - 4], [r + 4, stopa + 0.35 * u, r * 0.55 + 4], ZOLTY); m.box([-r - 2, y - 0.5 * u, -r - 2], [r + 2, y - 0.3 * u, r * 0.55 + 2], OPASKA);
  const lina = h.ruch((S, q) => { q[0] = h.dx(S[h.at + 6]); q[1] = y; q[2] = S[h.at]; q[3] = h.dy(S[h.at + 5]); }), chwyt = h.ruch((S, q) => { q[0] = h.dx(S[h.at + 6]); q[1] = h.dy(S[h.at + 5]); q[2] = S[h.at]; });
  rusza(c, lina, 7); m.box([-h.k, 0, -h.k], [h.k, 1, h.k], LINA); rusza(c, chwyt); m.box([-0.12 * u, 0, -0.12 * u], [0.12 * u, 0.12 * u, 0.12 * u], ZOLTY);
  kaseta(c, 0, 0, 0, h.rod, h.long, h.wiezie = h.ruch((S, q) => { q[0] = h.dx(S[h.at + 6]); q[1] = h.dy(S[h.at + 5]); q[2] = S[h.at] > 0.5 && S[h.at + 7] > 1.5 && S[h.at + 7] < 2.5 ? 1 : 0; q[3] = S[h.at + 8]; }));
}

/** Dostawa: naczepa z zielonym kontenerem i czterema swiezymi kasetami. Pusta odjezdza. */
function dostawa(c, i) {
  const h = c.hala, { s, m } = c, y = i.y0 + h.wheels, half_ = Math.min(2 * h.cell + 7, 0.5 * (i.x1 - i.x0)), tall = h.long + 0.62 * h.u, z = 22, x = i.cx, slot = h.ruch((S, q) => { q[0] = S[h.at + 35]; q[2] = S[h.at + 34]; });
  if (i.y0 > 1) s.box([i.x0, 0, -40], [i.x1, i.y0, 40], C.concrete, { step: 50 }); s.box([i.x0 + 6, i.y0, -30], [i.x1 - 6, i.y0 + 0.8, 30], w(paint(0xe8ae2c, { rough: 0.7 }), G.none));
  rusza(c, slot); const cab = [i.x0 + 2, x - half_ - 4], sz = cab[1] - cab[0], wys = Math.min(46, 0.42 * tall);
  if (sz > 10) { m.box([cab[0], y - 5, -z], [cab[1], y + wys, z], RURA, { bevel: 2 }); m.box([cab[0] - 0.4, y + 0.55 * wys, -z + 3], [cab[0] + 0.7 * sz, y + wys - 4, z + 0.5], SZYBA); }
  m.box([i.x0 + 2, y - 6, -z], [i.x1 - 2, y, z], RAMA); for (const q of [i.x0 + 13, i.x1 - 34, i.x1 - 13]) for (const e of [-1, 1]) { m.cyl([q, i.y0 + 9, e * (z - 6)], [q, i.y0 + 9, e * (z + 1)], 9, OPONA, { n: 18 }); m.cyl([q, i.y0 + 9, e * (z + 1)], [q, i.y0 + 9, e * (z + 1.6)], 4, POKRYWA, { n: 12 }); }
  // Kontener bez przedniej sciany, zeby bylo widac kasety.
  const a = x - half_, b = x + half_, t = y + tall; m.box([a, y, -z], [b, t, -z + 3], KONTENER); for (const [p, q] of [[a, a + 3.5], [b - 3.5, b]]) m.box([p, y, -z + 3], [q, t, z], KONTENER); m.box([a, t - 4, -z + 3], [b, t, z], KONTENER); m.box([a, y, -z + 3], [b, y + 1.5, z], KONTENER); m.box([a + 3.5, y + 1.5, -z + 3], [b - 3.5, t - 4, -z + 3.6], GLEBIA);
  for (let j = 0; j < 4; j++) kaseta(c, x + (j - 1.5) * h.cell, y + h.long + 1.5, 0, 0.36 * h.cell, h.long, h.ruch((S, q) => { q[0] = S[h.at + 35]; q[2] = S[h.at + 34] > 0.5 && S[h.at + 40 + j] > -0.5 ? 1 : 0; q[3] = 0; }));
}
/** Plac: plyta, plot i te pojemniki, ktore gracz juz tu odstawil. */
function plac(c, i) {
  const h = c.hala, { s } = c, y = i.y0 + h.slab, z0 = -96, z1 = 44, wys = Math.min(20, h.u);
  if (i.y0 > 1) s.box([i.x0, 0, z0], [i.x1, i.y0, z1], C.concrete, { step: 60 }); s.box([i.x0, i.y0, z0], [i.x1, y, z1], w(C.concrete, G.none), { step: 60 });
  h.pads.slice(0, 4).forEach((x, n) => { s.box([x - h.cask - 1, y, -h.cask - 1], [x + h.cask + 1, y + 1.2, h.cask + 1], paint(0xc2c8ce, { rough: 0.8 })); rusza(c, h.ruch((S, q) => { q[2] = S[h.at + 48 + n]; })); pojemnik(c, h, x, y + 1.2); });
  // Dalsze rzedy, ktore sa juz pelne.
  const z = -h.cask * 2 - 8; if (z - h.cask > z0 - 40) { rusza(c, h.ruch((S, q) => { q[2] = S[h.at + 44] > 0.5 ? 1 : 0; })); for (const x of h.pads.slice(0, 4)) pojemnik(c, h, x, y, Math.max(z, z0 + h.cask + 4)); }
  const P = [[i.x0, z1], [i.x0, z0], [i.x1, z0], [i.x1, z1], [i.x0, z1]], f = w(POKRYWA, G.none); for (let k = 0; k + 1 < P.length; k++) { const [a, b] = [P[k], P[k + 1]], L = Math.hypot(b[0] - a[0], b[1] - a[1]), n = Math.max(1, Math.round(L / 46)), at = (t, q) => [a[0] + (b[0] - a[0]) * t, y + q * wys, a[1] + (b[1] - a[1]) * t], g = k === 3 ? w(f, G.walls) : f; for (let j = 0; j <= n; j++) s.bar(at(j / n, 0), at(j / n, 0.95), 1.4, g); for (const q of [0.85, 0.45]) s.bar(at(0, q), at(1, q), 0.9, g); }
}

/** To, co w elektrowni zgodnej ze schematem zastepuje zwykle elementy hali paliwa. */
export const HALA = { store: basen, crane: suwnica, supply: dostawa, yard: plac };
/** Szyb, kanal i czesci reaktora; wolane przed elementami, bo zbiornik pyta potem, gdzie lezy jego pokrywa. */
export function nadReaktorem(c) { if (!c.hala) return; const s = c.s, wolne = { host: undefined }; s.with(wolne, () => { czesci(c, c.hala); szyb(c, c.hala); }); }

/** Blekit w wodzie dookola kaset, ktore niedawno pracowaly, i ta reakcja, ktora ruszyla poza praca reaktora. */
export function makeBlask(c) {
  const h = c.hala; if (!h) return null;
  const a = [], b = [], dno = h.dno, core = c.core, add = (x, y, r, z, slot, k) => { a.push(x, y, r, z); b.push(slot, k); };
  h.racks.forEach((x, n) => add(x, dno + h.long / 2, 1.25 * h.long, 1.4, h.at + 92 + n, 0.2)); add(0, -h.long / 2, 1.3 * h.long, 1.6, h.ruch((S, q) => { q[0] = S[h.at + 9]; }), c.zgodna ? 0.8 : 0.3);
  const ruch = h.wiezie, pal = h.ruch((S, q) => { q[0] = h.dx(S[h.at + 58]); q[1] = S[h.at + 46]; q[2] = S[h.at + 47]; });
  const g = new THREE.InstancedBufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0]), 3)); g.setIndex([0, 1, 2, 0, 2, 3]);
  add(0, dno + h.long / 2, 5.5 * h.u, 1.8, pal, 2); if (core) add(core.cx, core.cy, 5.5 * h.u, 1.8, pal, 3);
  const at = b.filter((_, k) => k % 2 === 0), moc = b.filter((_, k) => k % 2); // Numer w tablicy i sila; 2 i 3 to reakcja w basenie i w rdzeniu.
  const co = at.map((_, n) => n < h.racks.length ? 0 : n === h.racks.length ? 1 : moc[n] === 2 ? 2 : 3);
  g.setAttribute('aA', new THREE.InstancedBufferAttribute(new Float32Array(a), 4)); g.setAttribute('aB', new THREE.InstancedBufferAttribute(new Float32Array(at.flatMap((v, n) => [v, moc[n], co[n], 0])), 4)); g.instanceCount = at.length;
  const m = new Shader({ transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, uniforms: own({ uGdzie: { value: new THREE.Vector2(ruch, pal) }, uWoda: { value: new THREE.Vector4(h.water, dno, ...h.pool) }, uKanal: { value: h.tube ? 1 : 0 } }), vertexShader: /* glsl */`
attribute vec4 aA, aB; ${HEAD} uniform vec2 uGdzie; varying vec2 vQ; varying float vS; varying vec2 vY; flat varying float vB;
void main() {
  int o = int(aB.x + .5); float s = state(o)[o & 3], k = aB.y; vec3 P = vec3(aA.xy, aA.w); float r = aA.z;
  if (aB.z > .5 && aB.z < 1.5) { vec4 q = state(int(uGdzie.x + .5)); P.xy += q.xy; s *= q.z; }
  else if (aB.z > 1.5) { vec4 q = state(int(uGdzie.y + .5)); s = aB.z < 2.5 ? q.y : q.z; if (aB.z < 2.5) P.x = q.x; k = 1.1 * (1. + .06 * sin(uTime * 23.)); s *= s; }
  P.xy += position.xy * r; vQ = position.xy; vS = s * k; vY = P.xy; vB = aB.z; gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.); if (s < .01) gl_Position = vec4(2., 2., 2., 1.);
}`, fragmentShader: /* glsl */`
${HEAD} uniform vec4 uWoda; uniform float uKanal; varying vec2 vQ; varying float vS; varying vec2 vY; flat varying float vB;
// Blekit nie wychodzi z wody: ten w basenie konczy sie na jego scianach. Kaseta na haku swieci tez w szybie reaktora, ale nie w graficie, bo tam wody dookola nie ma.
void main() { float d = length(vQ * vec2(1.35, 1.)); if (d > 1. || vY.y > uWoda.x || ((vB < .5 || vB > 1.5 && vB < 2.5 || vB < 1.5 && uKanal > .5) && (vY.x < uWoda.z || vY.x > uWoda.w) || vB < 2.5 && vY.y < uWoda.y && (vB < .5 || vB > 1.5 || uKanal > .5 || vY.x > uWoda.z && vY.x < uWoda.w))) discard; float a = pow(1. - d, 2.2); gl_FragColor = vec4((vec3(.02, .22, .95) * a + vec3(.35, .65, 1.) * pow(a, 5.) * step(.8, vS)) * vS, 1.); ${FINISH} }` });
  const mesh = new THREE.Mesh(g, m); mesh.frustumCulled = false; mesh.renderOrder = 3; return mesh;
}
