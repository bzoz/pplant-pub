// Po czym chodzi sie w hali reaktora RBMK. Reaktor siedzi w betonowym bloku, ktory przegradza hale na cala glebokosc: jego wierzch z napedami pretow jest
// podloga hali, a obok pod wlasnym dachem lezy walczak i stoi pompa. Z jednej strony bloku jest wtrysk i basen na paliwo, z drugiej przejscie do turbin.
// Wszystkie miary wynikaja z ukladu elektrowni.
import { C } from './parts.js';
import { BELKA, GR, LUKA, POL, WYS, bez, clamp, od } from './pomosty.js';

/** Obrot, przy ktorym z (x, z) patrzy sie na (tx, tz). */
const ku = (x, z, tx, tz) => Math.atan2(x - tx, z - tz);

export function przyBloku(b, przod) {
  const { c } = b, { M, T } = c, h = c.hala, v = M.find('vessel'), B = v.inner, e = B.side, dom = c.houses.find(q => q.kind === 'reactor'), hala = c.houses.find(q => q.kind === 'hall'), basen = M.find('store'), D = dom.D - T, X = u => (e > 0 ? v.x1 : v.x0) + e * u;
  const szer = v.x1 - v.x0, P2 = v.y1, dach = B.annex[0].y1, daleko = B.annex[0].x1 - B.annex[0].x0, lewy = X(-szer), prawy = X(daleko), W = B.wall, R = (a, q, z0, z1) => { const [x0, x1] = od(a, q); return { x0, x1, z0, z1 }; };
  // ---- Wierzch bloku i dach nad walczakiem. Klocki nad kanalami wystaja kawalek ponad posadzke.
  const RC = Math.min((szer - 2 * W) / 2, D - T) * 0.86, zs = Math.min(150, D - 70), L = 1.3 * (dach - P2), stopien = X(-W);
  b.pomost([R(lewy, X(0), -D, D)], P2, { bezBryly: true }); b.podlogi.push({ ...R(v.cx - RC, v.cx + RC, -RC, RC), y: P2 + 3, kolo: { x: v.cx, r: RC } }); b.pomost([R(X(0), prawy, -D, D)], dach, { bezBryly: true });
  b.schody(stopien - e * L, stopien, zs, zs + 2 * POL, P2, dach); b.pomost([R(stopien, X(0), zs, zs + 2 * POL)], dach, { belka: 3 }); for (const [p, q] of [[-D, zs], [zs + 2 * POL, D]]) b.barierka(dach, [[X(1), p], [X(1), q]]);
  const przodem = RC + 12; b.porecz(P2, ...od(v.cx - 0.7 * RC, v.cx + 0.7 * RC), przodem);
  // ---- Od strony basenu: schody, pomost przy wtrysku, brzeg basenu i hala nad wtryskiem.
  const wtrysk = M.find('injection'), pw = M.items.find(i => i.kind === 'pump' && wtrysk && Math.abs(i.cx - wtrysk.cx) < 160 && i.y0 > 60), xl = e > 0 ? basen.x1 + 8 : basen.x0 - 8, dalszy = e > 0 ? basen.x0 : basen.x1, PB = h.rim, P1 = pw && pw.y0 - 9 > 80 && PB - pw.y0 > 90 ? pw.y0 - 9 : null, Zb = 119;
  const k = b.klatka({ x: lewy - e * 7, kier: -e, z1: D - 11, poziomy: [1.6, P1, PB, P2, b.gora?.y].filter(y => y), dno: 1.6 }), [w0, w1] = k.w, wej = e > 0 ? w0 : w1, koniec = e > 0 ? k.x0 : k.x1, nogi = (l, z, y) => { for (const x of l) b.slup(x, z, 1.6, y - GR, 4); };
  const otwor = { x0: k.x0, x1: k.x1, z0: k.z0, z1: D + 1 }, wzdluzKlatki = (y, x) => b.barierka(y, [[x, k.z0 - 1], [wej, k.z0 - 1]]);
  b.pomost(bez([R(xl, lewy, -D, D)], otwor), P2); b.barierka(P2, [[xl + e, -D], [xl + e, D]]); b.barierka(P2, [[koniec - e, D], [koniec - e, k.z0 - 1], [wej, k.z0 - 1]]);
  for (const z of [-0.6 * D, k.z0 - 6]) b.slup(xl + e * 7, z, 1.6, P2 - GR, 5); { const [x0, x1] = od(lewy - e * 6, lewy); b.s.box([x0, P2 - 18, -D], [x1, P2 - GR - 9, D], BELKA, { step: 60 }); }
  // Brzeg basenu: sciana basenu sama jest chodnikiem, a za nia az do schodow biegnie pomost.
  b.pomost([R(dalszy, lewy, Zb, k.z0)], PB, { belka: 7 }); b.podlogi.push({ ...R(dalszy, e > 0 ? basen.x1 : basen.x0, 104, Zb), y: PB }); const zr = 108; b.porecz(PB, ...od(dalszy + e, e > 0 ? basen.x1 : basen.x0), zr); b.barierka(PB, [[e > 0 ? basen.x1 : basen.x0, zr], [e > 0 ? basen.x1 : basen.x0, Zb + 1], [lewy, Zb + 1]]); b.barierka(PB, [[dalszy + e, zr], [dalszy + e, k.z0 - 1], [wej, k.z0 - 1]]);
  { const brama = c.doors?.[c.houses.filter(q => !q.low).indexOf(dom)]?.[0] ?? 1e9, n = Math.max(2, Math.round(Math.abs(xl - dalszy) / 130)); for (let j = 0; j <= n; j++) { const x = dalszy + e * 8 + (xl - dalszy - e * 8) * j / n; if (Math.abs(x - brama) > 52) b.slup(x, k.z0 - 6, 1.6, PB - GR, 4.5); } }
  if (P1) { b.pomost([R(xl, lewy, 56, k.z0)], P1); b.porecz(P1, ...od(xl, lewy), 59); b.barierka(P1, [[xl + e, 59], [xl + e, k.z0 - 1], [wej, k.z0 - 1]]); for (const z of [66, k.z0 - 8]) nogi([xl + e * 8, (xl + lewy) / 2, lewy - e * 8], z, P1); }
  // ---- Od strony turbin: z dachu nad walczakiem schodzi sie na poziom turbiny, a nizej sa drzwi do walczaka i do pompy.
  const wskaz = [{ y: P2, ...(([x0, x1]) => ({ x0, x1 }))(od(v.cx - 0.7 * RC, v.cx + 0.7 * RC)), z: przodem }, { y: PB, ...(([x0, x1]) => ({ x0, x1 }))(od(dalszy, lewy)), z: zr }]; if (P1) wskaz.push({ y: P1, ...(([x0, x1]) => ({ x0, x1 }))(od(xl, lewy)), z: 59 });
  const S = hala && (e > 0 ? hala.x0 : hala.x1), pas = hala ? Math.abs(S - prawy) : 0;
  if (hala && (S - prawy) * e > 60 && c.blokDrzwi) {
    const y = hala.levels.map(l => l.y).sort((p, q) => q - p), yt = y[0] ?? 1.6, [pompa, walczak] = c.blokDrzwi, Ls = clamp(1.1 * Math.abs(dach - yt), 34, pas - 20), xs = prawy + e * Ls, z1 = D - 10, yn = y.find(q => q < yt && q - pompa.y > 60 && walczak.y - q > 60), dh = [44, 44 + 2 * POL], sr = (dh[0] + dh[1]) / 2, ZA = 40, ZS = 140, ZK = ZS + 2 * POL, xd = (xs + S) / 2;
    b.schody(prawy, xs, ZS, ZK, dach, yt); for (const [p, q] of [[-D, ZS], [ZK, D]]) b.barierka(dach, [[prawy - e, p], [prawy - e, q]]);
    b.pomost([R(prawy, S, ZA, ZS), R(xs, S, ZS, ZK)], yt, { belka: 5 }); b.barierka(yt, [[prawy, ZA + 3], [S, ZA + 3]]); b.barierka(yt, [[prawy, ZS - 1], [xs, ZS - 1]]);
    const przez = y => { b.przejscie({ ...(([x0, x1]) => ({ x0, x1 }))(od(S, S + e * T)), z0: dh[0], z1: dh[1], y }); b.tablica('Hala turbin', S - e * 3, y + WYS + 9, sr, { yaw: -e * Math.PI / 2, w: 56, styl: 'drzwi' }); b.tablica(y === yt ? 'Hala reaktora' : 'Pompa obiegowa', S + e * (T + 3), y + WYS + 9, sr, { yaw: e * Math.PI / 2, w: 66, styl: 'drzwi' }); };
    const doPokoju = (d, nazwa) => { b.przejscie({ ...(([x0, x1]) => ({ x0, x1 }))(od(prawy - e * W, prawy)), z0: d.z0, z1: d.z1, y: d.y, gotowe: true }); b.tablica(nazwa, prawy + e * 3, d.y + WYS + 9, (d.z0 + d.z1) / 2, { yaw: e * Math.PI / 2, w: 60, styl: 'drzwi' }); b.pomost([R(X(0), prawy - e * W, -D, D)], d.y, { bezBryly: true }); };
    przez(yt); b.drabina({ x: xd, z: ZK, y0: walczak.y, y1: yt, kier: 1 }); b.pomost([R(prawy, S, ZS, z1)], walczak.y, { belka: 5 }); b.barierka(walczak.y, [[prawy, ZS + 1], [S, ZS + 1]]); b.barierka(walczak.y, [[prawy, z1 - 1], [S, z1 - 1]]); doPokoju(walczak, 'Walczak');
    for (const x of [prawy + e * 8, S - e * 8]) { b.slup(x, ZA + 9, 1.6, yt - GR, 4); b.slup(x, ZS - 8, 1.6, yt - GR, 4); b.slup(x, z1 - 8, 1.6, walczak.y - GR, 4); }
    if (yn) { const xm = S - e * 17; przez(yn); b.pomost([R(prawy, S, ZA, ZS)], yn, { belka: 5 }); b.barierka(yn, [[prawy, ZA + 3], [S, ZA + 3]]); b.porecz(yn, ...od(prawy, S), ZS - 1, [xm]); b.drabina({ x: xm, z: ZS, y0: pompa.y, y1: yn, kier: 1 }); b.pomost([R(prawy, S, ZA, z1)], pompa.y, { belka: 7 }); b.barierka(pompa.y, [[prawy, ZA + 3], [S, ZA + 3]]); b.barierka(pompa.y, [[prawy, z1 - 1], [S, z1 - 1]]); doPokoju(pompa, 'Pompa obiegowa'); }
    b.miejsce('walczak', 'Przed walczakiem', 'Reaktor', X(0.42 * daleko), walczak.y, 150, { pitch: 0.06 }); if (yn) { const [px] = B.pump; b.miejsce('pompa', 'Przy pompie obiegowej', 'Reaktor', px + e * 62, pompa.y, 128, { yaw: ku(px + e * 62, 128, px, 0), pitch: 0.2 }); }
  }
  // Na scianie bloku od strony basenu duzy napis na kazdym poziomie: za nia jest reaktor, ktorego stad nie widac.
  for (const y of [P1, PB]) if (y) b.tablica('Reaktor RBMK', lewy - e * 2, y + 44, 96, { yaw: -e * Math.PI / 2, w: 88, h: 13, styl: 'drzwi' });
  // ---- Nazwy czesci hali: pokoje walczaka i pompy sa osobnymi miejscami.
  { const cala = b.strefy.find(s => s.dom === dom), pokoj = (nazwa, y0, y1) => b.strefy.unshift({ ...R(X(0), prawy, -D, D), y0, y1, dom, nazwa }); cala.nazwa = 'Hala reaktora'; pokoj('Pompa obiegowa', B.pool.y1, P2 - 76); pokoj('Walczak', P2 - 76, dach - 8); }
  // ---- Napisy, tablice i miejsca. Walczak, pompa i zawor sa czesciami bloku, wiec maja w modelu wlasne numery.
  const pulpit = (id, nazwa, x, y, z, f, w = 62) => { if (id === undefined) return; const h = w * 17.5 / 44; for (const d of [-0.3, 0.3]) b.s.bar([x + d * w, y, z - 0.6], [x + d * w, y, f], 1.6, BELKA); b.s.box([x - w / 2 - 0.8, y - h / 2 - 0.8, z - 1.6], [x + w / 2 + 0.8, y + h / 2 + 0.8, z - 0.4], C.dark); b.pulpity.push({ id, nazwa, x, y, z, w, h }); };
  { const A = B.drum, r = (A.y1 - A.y0) / 2, [px, py] = B.pump, [vx, vy] = B.valve; pulpit(B.ids?.[0], 'Walczak', (A.x0 + A.x1) / 2 - 0.14 * (A.x1 - A.x0), A.y0 + 1.1 * r, r + 5, r - 8); pulpit(B.ids?.[1], 'Pompa obiegowa', px, py + 66, 24, 12, 50); pulpit(B.ids?.[3], 'Zawór bezpieczeństwa', vx - e * 34, vy - 40, 6, -20, 50); }
  // Z poczatku spaceru widac tablice, napedy pretow i dach walczaka.
  const start = { x: v.cx - e * 0.85 * RC, z: Math.min(przodem + 106, D - 30) }; b.miejsca.unshift({ k: 'reaktor', nazwa: 'Hala reaktora', grupa: 'Reaktor', x: start.x, y: P2, z: start.z, yaw: ku(start.x, start.z, v.cx + e * 0.15 * RC, 0), pitch: -0.1, ukryte: false });
  b.miejsce('naddach', 'Nad walczakiem', 'Reaktor', X(0.3 * daleko), dach, 90, { yaw: ku(X(0.3 * daleko), 90, v.cx - e * 60, 0), pitch: -0.2 }); if (P1) b.miejsce('wtrysk', 'Wtrysk awaryjny', 'Reaktor', wtrysk.cx + e * 34, P1, 150, { pitch: 0.1 });
  b.miejsce('basen', 'Na brzegu basenu', 'Hala paliwa', basen.cx + e * 0.3 * basen.hw, PB, zr + 6.5, { yaw: e * 0.3, pitch: -0.72 }); const s = M.find('supply'); if (s) b.miejsce('dostawa', 'Dostawa paliwa', 'Hala paliwa', s.cx + e * 60, 1.6, Math.min(200, D - 40), { pitch: 0.12 });
  b.wskazniki([...wskaz, { y: 1.6, x0: dom.x0 + T, x1: lewy, z: 0, stoi: 1 }], przod);
  return k;
}
