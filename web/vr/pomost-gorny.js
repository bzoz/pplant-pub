// Pomost pod dachem: jedna kladka wzdluz calej elektrowni, od konca hali paliwa do konca hali turbin. Wisi na belkach dachu przed urzadzeniami, wiec widac z niej
// wszystko z gory. Wchodzi sie na nia klatka schodowa przy basenie albo drabina z poziomu turbiny. Wszystkie miary wynikaja z ukladu elektrowni.
import { C } from './parts.js';
import { dopisz } from './words.js';
import { BELKA, GR, LUKA, WYS, clamp, od } from './pomosty.js';
import { isBlock } from './rbmk.js';

dopisz({ 'Pomost pod dachem': 'Roof catwalk', 'Pod dachem, nad basenem': 'Catwalk above the pool', 'Pod dachem, nad reaktorem': 'Catwalk above the reactor', 'Pod dachem, nad obudową reaktora': 'Catwalk above the containment', 'Pod dachem, nad turbiną': 'Catwalk above the turbine' });

const SZER = 38, GLOWA = 42;
/** Na jakiej wysokosci idzie pomost w hali reaktora i w hali turbin; `null`, gdy pod dachem nie ma na niego miejsca. */
export function gora(c) {
  const dom = c.houses.find(h => h.kind === 'reactor' && !h.low), v = c.M.find('vessel'), con = c.M.find('containment'); if (!dom || !c.hala || !v) return null;
  // Nad obudowa albo nad dachem walczaka musi zostac miejsce na belki, a tam, gdzie sie chodzi, takze na glowe.
  const y = Math.max(c.hala.rim + 72, con ? con.y1 + GR + 11 : isBlock(v) ? Math.max(v.y1 + 72, v.inner.annex[0].y1 + WYS + GR + 6) : v.y1 + 40); if (y > dom.top - 23 - GLOWA) return null;
  const hala = c.houses.find(h => h.kind === 'hall'), nad = hala && Math.max(1.6, ...hala.levels.map(l => l.y)), lo = nad + WYS + 24, hi = hala && hala.top - 44 - GLOWA;
  return { y, yh: !hala || lo > hi ? null : y >= lo && y <= hi ? y : clamp(nad + 90, lo, hi), nad };
}

/** `k` to klatka schodowa hali paliwa, ktora dochodzi az tutaj. */
export function pomostGorny(b, k) {
  const { c } = b, { M, T } = c, { y, yh, nad } = b.gora, dom = c.houses.find(h => h.kind === 'reactor' && !h.low), hala = c.houses.find(h => h.kind === 'hall'), con = M.find('containment'), z1 = k.z0, z0 = z1 - SZER, belka = 5;
  const R = (a, q, p, r) => { const [x0, x1] = od(a, q); return { x0, x1, z0: p, z1: r }; }, d = hala ? Math.sign(hala.x0 + hala.x1 - dom.x0 - dom.x1) : 1, koniec = d > 0 ? dom.x0 + T + 14 : dom.x1 - T - 14, sciana = d > 0 ? dom.x1 - T : dom.x0 + T;
  /** Prety, na ktorych pomost wisi u belek dachu. */
  const wisi = (h, h0, a, q, za, zb, chord, bezZ = () => false) => { const [x0, x1] = od(a, q); for (const x of h.xs ?? []) if (x > x0 + 4 && x < x1 - 4) for (const z of [za + 1, zb - 1]) if (!bezZ(x, z)) { b.s.bar([x, h0 - GR - belka, z], [x, h.top - 9 - chord, z], 2.2, BELKA); b.s.box([x - 3, h0 - GR - belka - 1.5, z - 3], [x + 3, h0 - GR - belka, z + 3], C.dark); } };
  const wejscie = [(k.w[0] + k.w[1]) / 2, k.w[1] - k.w[0]], przyWejsciu = (x, z) => z > z1 - 4 && Math.abs(x - wejscie[0]) < wejscie[1] / 2 + 3;
  // ---- Hala turbin: przejscie przez sciane, pomost do konca hali i drabina na poziom turbiny.
  const S = hala && (d > 0 ? hala.x0 : hala.x1), hz1 = hala && hala.D - T - 10, hz0 = hz1 - SZER, rowno = yh !== null && Math.abs(yh - y) < 2, L = rowno ? 0 : Math.max(34, 1.15 * Math.abs(y - yh)), styk = S - d * 42, zejscie = styk - d * L;
  // Schody w dol nie moga stanac nad obudowa ani przed klatka schodowa.
  const laczy = hala && yh !== null && hz0 < z0 && (rowno || !con || (zejscie - d * 8 - con.cx) * d > Math.sqrt(Math.max(0, (con.hw + 12) ** 2 - z0 * z0))) && (zejscie - (d > 0 ? k.x1 : k.x0)) * d > 0, kres = laczy ? zejscie : sciana - d * 2;
  b.pomost([R(koniec, kres, z0, z1)], y, { belka }); b.porecz(y, ...od(koniec, kres), z0 + 1); b.porecz(y, ...od(koniec, kres), z1 - 1, [wejscie]); b.barierka(y, [[koniec + d, z0 + 1], [koniec + d, z1 - 1]]); if (!laczy) b.barierka(y, [[kres - d, z0 + 1], [kres - d, z1 - 1]]);
  wisi(dom, y, koniec, kres, z0, z1, 14, przyWejsciu); b.tablica('Pomost pod dachem', wejscie[0], y - 12, z0 - 1, { yaw: Math.PI, w: 70, styl: 'drzwi' });
  const strefa = (h, a, q, p, r, h0) => b.strefy.unshift({ ...R(a, q, p, r), y0: h0 - 3, y1: h.top, dom: h, nazwa: 'Pomost pod dachem' }); strefa(dom, koniec - d * 14, S ?? sciana, z0 - 2, z1 + 2, y); 
  const widok = (klucz, nazwa, x, h0, z, cel) => b.miejsce(klucz, nazwa, 'Pomost pod dachem', x, h0, z, { yaw: Math.atan2(x - cel[0], z), pitch: Math.max(-1, Math.atan2(cel[1] - h0 - 34, Math.hypot(x - cel[0], z))) });
  const basen = M.find('store'), v = M.find('vessel'); if (basen) widok('gora-basen', 'Pod dachem, nad basenem', basen.cx + d * 0.2 * basen.hw, y, z0 + 10, [basen.cx, c.hala.rim - 10]); widok('gora-reaktor', con ? 'Pod dachem, nad obudową reaktora' : 'Pod dachem, nad reaktorem', v.cx - d * 60, y, z0 + 10, [v.cx, con ? con.y1 : v.y1]);
  if (!laczy) return;
  if (!rowno) b.schody(zejscie, styk, z0, z1, y, yh);
  b.pomost([R(styk, S, hz0, z1)], yh, { belka }); b.barierka(yh, [[styk + d, z0], [styk + d, hz0 + 1], [S, hz0 + 1]]); b.barierka(yh, [[styk, z1 - 1], [S, z1 - 1]]); strefa(dom, zejscie - d * 2, S, hz0 - 2, z1 + 2, Math.min(y, yh));
  const zd = [hz0 + 1, hz1 - 1], zs = (hz0 + hz1) / 2, [p0, p1] = od(S, S + d * T); b.przejscie({ x0: p0, x1: p1, z0: zd[0], z1: zd[1], y: yh, h: Math.min(WYS, hala.top - 16 - yh) });
  b.tablica('Hala turbin', S - d * 3, yh + WYS + 9, zs, { yaw: -d * Math.PI / 2, w: 50, styl: 'drzwi' }); b.tablica('Hala paliwa', S + d * (T + 3), yh + WYS + 9, zs, { yaw: d * Math.PI / 2, w: 50, styl: 'drzwi' });
  // Drabina staje z dala od drzwi do nastawni.
  const od_ = S + d * T, dal = d > 0 ? hala.x1 - T - 12 : hala.x0 + T + 12, drzwi = b.wejscia.find(q => q.do[0] === 'sterownia')?.x ?? 1e9, xd = [dal - d * 22, dal - d * 90, dal - d * 150].find(x => Math.abs(x - drzwi) > 40) ?? dal - d * 22;
  b.pomost([R(od_, dal, hz0, hz1)], yh, { belka }); b.porecz(yh, ...od(od_, dal), hz0 + 1, [[xd, LUKA]]); b.porecz(yh, ...od(od_, dal), hz1 - 1); b.barierka(yh, [[dal - d, hz0 + 1], [dal - d, hz1 - 1]]); wisi(hala, yh, od_, dal, hz0, hz1, 32); strefa(hala, od_, dal, hz0 - 2, hz1 + 2, yh);
  b.drabina({ x: xd, z: hz0, y0: nad, y1: yh, kier: -1 }); b.tablica('Pomost pod dachem', xd, yh - 12, hz0 - 1, { yaw: Math.PI, w: 60, styl: 'drzwi' }); const t = M.find('turbine'); if (t) widok('gora-turbina', 'Pod dachem, nad turbiną', t.cx - d * 40, yh, hz0 + 10, [t.cx + d * 30, t.cy]);
}
