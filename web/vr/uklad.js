// Gdzie w elektrowni stoja pomosty, schody, drabiny i przejscia: po tych samych budynkach i urzadzeniach, ktore widac z zewnatrz i na schemacie. W srodku
// wszystko jest cale, wiec pomosty biegna wzdluz przedniej sciany i patrzy sie z nich na urzadzenia ustawione tak jak na rysunku: w tej samej kolejnosci,
// na tych samych wysokosciach. Wszystkie miary wynikaja z ukladu elektrowni, a nie z liczb wpisanych pod jedna z nich.
import { GROUP as G, paint } from './solid.js';
import { C } from './parts.js';
import { zywe } from './otuliny.js';
import { szczegoly } from './szczegoly.js';
import { opisy } from './opisy.js';
import { chlodnia } from './chlodnia.js';
import { przyBloku } from './uklad-rbmk.js';
import { isBlock } from './rbmk.js';
import { gora, pomostGorny } from './pomost-gorny.js';
import { Budowa, POL, WYS, GR, LUKA, BELKA, clamp, od, bez } from './pomosty.js';

/** Obrot, przy ktorym z (x, z) patrzy sie na (tx, tz). */
const ku = (x, z, tx, tz) => Math.atan2(x - tx, z - tz);
const DRZWI = paint(0x2f6f9f, { rough: 0.45, metal: 0.2 }), SZYBKA = paint(0xbfe6ff, { rough: 0.2, glow: 0.2 });
/** Jak daleko od plaszczyzny rysunku siega przod urzadzenia: z samej geometrii. */
function przody(c) {
  const { s, M } = c, gdzie = new Map(M.items.map(i => [i, 0])), P = s.place; const l = M.items.filter(i => i.x1 - i.x0 < 420).map(i => [i, i.cx - 0.7 * i.hw, i.cx + 0.7 * i.hw]);
  for (let v = 0; v < s.n; v++) { const g = s.skin[4 * v + 3]; if (g < G.vessel || g > G.none) continue; const x = P[3 * v], y = P[3 * v + 1], z = P[3 * v + 2]; if (z > 200) continue; for (const [i, a, b] of l) if (x > a && x < b && y > i.y0 && y < i.y1 && z > gdzie.get(i)) gdzie.set(i, z); }
  return i => gdzie.get(i) || (i.hw ?? 30);
}

/**
 * Obudowa z reaktorem w srodku hali paliwa: PWR. W obudowie sa cztery poziomy: przy pompach, na wysokosci zbiornika, przy goracej rurze i na krawedzi szybu.
 * Miedzy nimi stoja drabiny, a schody sa na zewnatrz, za przejsciami w plaszczu.
 */
function wObudowie(b, przod) {
  const { c } = b, h = c.hala, M = c.M, T = c.T, con = M.find('containment'), dom = c.houses.find(q => q.kind === 'reactor'), hala = c.houses.find(q => q.kind === 'hall'), e = h.side, d = -e, cx = con.cx, Rz = con.hw, Rw = Rz - 16, kolo = { x: cx, r: Rw - 1.5 }, poza = { x: cx, r: Rz }, v = M.find('vessel'), sg = M.find('boiler') ?? v, pz = M.find('pressurizer'), basen = M.find('store'), xm = (v.cx + sg.cx) / 2;
  const goraca = Math.max(...M.pipes.filter(p => p.role === 'hot_leg').flatMap(p => p.pts.map(q => q[1])), v.cy), P2 = h.rim, P0 = con.y0 + 90, P1 = clamp(basen.y0 - 36, P0 + 90, P2 - 90), PR = clamp(goraca - 39, P1 + 84, P2 - 84), wysoko = P2 - P1 > 200;
  const xz = (z, k, R = Rz) => cx + k * Math.sqrt(Math.max(0, R * R - z * z)), cieciwa = (z, r = kolo.r - 3) => Math.sqrt(r * r - z * z), R = (a, q, z0, z1) => { const [x0, x1] = od(a, q); return { x0, x1, z0, z1 }; };
  const Z0 = v.hw + 14, Z1 = Z0 + 49, ZR = Z1 + 22, ZR2 = ZR + 53, Z2 = h.wglab + 12, ZS = 0.72 * Rw, wnetrze = z => R(cx - Rw, cx + Rw, z, Rw);
  // Drabiny: kazda konczy sie na krawedzi wyzszego pomostu; ostatnia wychodzi przez otwor w posadzce.
  const x1 = xm - 35, xr = cx + e * 0.68 * Rw, x2 = cx + e * 0.59 * Rw, xk = h.cavity[d > 0 ? 1 : 0] - d * 34, otwor = { x0: x2 - LUKA / 2, x1: x2 + LUKA / 2, z0: ZR2 - 42, z1: ZR2 - 16 };
  const przodem = (y, z, luki) => { const q = cieciwa(z + 3); b.porecz(y, cx - q, cx + q, z + 3, luki); return { y, x0: cx - q, x1: cx + q, z: z + 3 }; };
  const taras = pz && Math.abs(sg.cx - pz.cx) - sg.hw - pz.hw > 24 && Math.abs(sg.cx - pz.cx) - sg.hw - pz.hw < 90 ? (([p, q]) => ({ x0: p + 2, x1: q - 2, y: Math.max(sg.y1 + 6, P2 + 30) }))(sg.cx > pz.cx ? [pz.x1, sg.x0] : [sg.x1, pz.x0]) : null;
  // Pierwsze miejsce na liscie to poczatek spaceru: spod tylnej barierki widac naraz reaktor, wytwornice i rury miedzy nimi.
  // Staje sie tam, gdzie slupy zaslaniaja z nich najmniej.
  const slupy = [-0.42, 0, 0.42].map(k => cx + k * Rw), cal = (Math.min(v.x0, sg.x0) + Math.max(v.x1, sg.x1)) / 2, zo = x => Math.sqrt((Rw - 11) ** 2 - (x - cx) ** 2), slepe = x => { const q = 1 - ZS / zo(x); return [v, sg].reduce((n, i) => { const [a, e] = [x + (i.x0 - x) * q, x + (i.x1 - x) * q]; return n + slupy.reduce((m, s) => m + Math.max(0, Math.min(e, s + 7) - Math.max(a, s - 7)), 0) / (e - a); }, Math.abs(x - cal) / 900); };
  const xo = Array.from({ length: 41 }, (_, k) => cal + (k - 20) * 4).sort((p, q) => slepe(p) - slepe(q))[0]; b.miejsce('obieg', 'Reaktor z wytwornicą pary', 'Reaktor', xo, P1, zo(xo), { pitch: 0.17, yaw: 0.6 * Math.atan2(xo - cal, zo(xo)) });
  b.pomost([wnetrze(Z0)], P0, { kolo, belka: 12 }); b.pomost([wnetrze(Z1)], P1, { kolo, belka: 12 }); b.pomost(bez([wnetrze(Z2)], otwor), P2, { kolo, belka: 12 });
  const w0 = przodem(P0, Z0), w1 = przodem(P1, Z1, [x1]), w2 = przodem(P2, Z2, [xk, ...(taras ? [[(taras.x0 + taras.x1) / 2, taras.x1 - taras.x0 + 2]] : [])]);
  b.drabina({ x: x1, z: Z1, y0: P0, y1: P1, kier: -1 });
  if (wysoko) {
    b.pomost([R(cx - Rw, cx + Rw, ZR, ZR2)], PR, { kolo, belka: 9 }); przodem(PR, ZR, [xr]); { const q = cieciwa(ZR2 - 1); b.barierka(PR, [[cx - q, ZR2 - 1], [cx + q, ZR2 - 1]]); }
    b.drabina({ x: xr, z: ZR, y0: P1, y1: PR, kier: -1 }); b.drabina({ x: x2, z: otwor.z1, y0: PR, y1: P2, kier: -1 }); b.barierka(P2, [[otwor.x0 - 1, otwor.z1], [otwor.x0 - 1, otwor.z0 - 1], [otwor.x1 + 1, otwor.z0 - 1], [otwor.x1 + 1, otwor.z1]]);
  }
  for (const k of slupy) { const x = (k - cx) / Rw; b.slup(cx + x * Rw, ZS, con.y0 + 14, P2 - GR - 12, 5); for (const y of wysoko ? [P1, PR, P2] : [P1, P2]) b.zastrzal(cx + x * Rw, y - 8, ZS, 0, -1, y === PR ? 40 : 60); b.slup(cx + x * Rw, Z0 + 10, con.y0 + 14, P0 - GR, 5); }
  // Szyb: przy zamknietym reaktorze schodzi sie do samej pokrywy; gdy rusza wymiana paliwa, szyb zalewa woda i drabina jest zamknieta.
  const sucho = S => !h.open(S) && S[h.at + 3] < 0.01, zk = h.wglab - 2; b.podlogi.push({ x0: h.cavity[0] + 1, x1: h.cavity[1] - 1, z0: -zk, z1: zk, y: h.flange, poza: { x: v.cx, r: v.hw + 6 }, gdy: sucho }, { x0: xk - LUKA / 2, x1: xk + LUKA / 2, z0: h.wglab - 3, z1: Z2 + 2, y: P2 });
  b.s.box([xk - LUKA / 2, P2 - 2, h.wglab + 8], [xk + LUKA / 2, P2, Z2 + 1], C.dark); b.drabina({ x: xk, z: h.wglab - 2.5, y0: h.flange, y1: P2, kier: -1, gdy: sucho }); b.tablica('Pokrywa reaktora', xk + d * (LUKA / 2 + 17), P2 + 9.6, Z2 + 4.6, { w: 30, h: 6.4, styl: 'drzwi' }); { const [a, q] = h.cavity, y0 = h.flange - 6, y1 = P2 - 8; b.mur(a - 8, a, y0, y1, -zk, zk); b.mur(q, q + 8, y0, y1, -zk, zk); b.mur(a, q, y0, y1, zk, zk + 8); b.mur(a, q, y0, y1, -zk - 8, -zk); b.mury.push({ x: v.cx, z: 0, r: v.hw + 7, y0, y1: h.flange + 60 }); }
  // Pomost serwisowy miedzy szczytem stabilizatora i wytwornicy. Gdy schodzi tamtedy rura zrzutowa, konczy sie przed nia.
  if (taras) {
    const { x0, x1, y } = taras, zt = Z2 + 3, rura = M.pipes.filter(p => p.pts.some(([a, h], k) => a > x0 - 6 && a < x1 + 6 && h < y && k && p.pts[k - 1][1] > y)).map(p => p.w / 2 + 14), zb = Math.max(-Math.min(44, sg.hw - 12), ...rura), m = (x0 + x1) / 2; b.pomost([{ x0, x1, z0: zb, z1: zt }], y, { belka: 7 }); b.barierka(y, [[x0 + 1, zt - 1], [x0 + 1, zb + 1], [x1 - 1, zb + 1], [x1 - 1, zt - 1]]);
    for (const x of [x0 + 3, x1 - 3]) b.s.box([x - 2, P2, zt - 5], [x + 2, y - GR, zt - 1], BELKA); b.mur(x0, x1, P2, y - 6, zt - 5, zt - 1, { b: 1 }); b.drabina({ x: m, z: zt + 1.5, y0: P2, y1: y, kier: 1 }); b.tablica('Góra wytwornicy i stabilizatora', m, P2 + 15, zt + 2.6, { w: 40, h: 6.2, styl: 'drzwi' });
    for (const [i, x, k] of [[pz, pz.cx < m ? x0 : x1, pz.cx < m ? -1 : 1], [sg, sg.cx < m ? x0 : x1, sg.cx < m ? -1 : 1]]) for (const z of rura.length ? [zb + 4] : [-0.3 * i.hw, 0.3 * i.hw]) b.s.bar([x, y - 6, z], [x + k * (rura.length ? 20 : 12), Math.min(y - 16, i.y1 - 30), z * 0.9], 4, BELKA);
    b.miejsce('szczyt', 'Góra wytwornicy pary', 'Reaktor', m, y, 66, { yaw: sg.cx > m ? -0.5 : 0.5, pitch: -0.12 });
  }
  // Schody stoja przy przedniej scianie hali paliwa, tuz obok obudowy.
  const k = b.klatka({ x: cx + e * (Rz + 15), kier: e, z1: dom.D - T - 12, poziomy: [1.6, P0, P1, P2, ...(b.gora ? [b.gora.y] : [])], dno: 1.6 }), [s0, s1] = k.w, xs = e < 0 ? s0 - 14 : s1 + 14, xq = cx + e * 0.8 * Rz, sciana = e < 0 ? dom.x0 + T : dom.x1 - T, wej = e < 0 ? s0 : s1, dal = e < 0 ? s1 : s0;
  /** Pomost przy schodach, od przejscia w obudowie; `lewy` to koniec galerii, ktora biegnie dalej wzdluz basenu, `zt` jej tyl. */
  const przedsionek = (y, z, lewy = xs, zt = k.z0, mur = false, nad = null) => {
    const bi = xs - d, xo = xq + d, zo = Math.sqrt(Rz * Rz - (xo - cx) ** 2); b.pomost([R(xs, xq, z, k.z0)], y, { poza }); // Sciana basenu sama jest chodnikiem az do lustra wody, wiec pomost zaczyna sie dopiero za nia.
    if (lewy !== xs) { const l = [R(lewy, xs, z, zt)], s = nad && { x0: nad.x0, x1: nad.x1, z0: z - 1, z1: 120 }; b.pomost(s ? bez(l, s) : l, y, { belka: 10 }); if (s) b.podlogi.push({ ...s, z0: z, y }); } const kon = lewy + d;
    b.barierka(y, [[xz(z + 3, e, Rz + 1), z + 3], [mur ? lewy : kon, z + 3]]); if (!mur) b.barierka(y, [[kon, z + 3], [kon, zt - 1]]); if (lewy !== xs) b.barierka(y, [[mur ? lewy : kon, zt - 1], [bi, zt - 1]]); b.barierka(y, [[bi, zt - 1], [bi, k.z0 - 1], [wej, k.z0 - 1]]); b.barierka(y, [[xo, zo], [xo, k.z0 - 1], [dal, k.z0 - 1]]); return (([x0, x1]) => ({ y, x0, x1, z: z + 3 }))(od(lewy, xz(z + 3, e)));
  };
  const D1 = Z1 + 8, dz = [D1, D1 + 2 * POL], srodek = (dz[0] + dz[1]) / 2, ZB = 106, wtrysk = M.find('injection'), galeria = wtrysk && !(wtrysk.x0 > con.x0 && wtrysk.x1 < con.x1) ? (e < 0 ? Math.min(xs, wtrysk.x0 - 24) : Math.max(xs, wtrysk.x1 + 24)) : xs;
  const g0 = przedsionek(P0, D1 - 6), g1 = przedsionek(P1, D1 - 6, galeria, 206), g2 = przedsionek(P2, ZB, sciana, 214, true, basen);
  const przez = (k, y, za, zb) => { const [x0, x1] = od(xz(zb, k, Rw) - k, xz(za, k) + k); b.przejscie({ x0, x1, z0: za, z1: zb, y }); };
  for (const y of [P0, P1, P2]) { przez(e, y, ...dz); b.tablica('Obudowa reaktora', xz(dz[0], e) + e * 3, y + WYS + 9, srodek, { yaw: e * Math.PI / 2, w: 74, styl: 'drzwi' }); b.tablica(y === P2 ? 'Hala paliwa' : 'Schody', xz(dz[1], e, Rw) - e * 4, y + WYS + 9, srodek, { yaw: -e * Math.PI / 2, w: y === P2 ? 56 : 40, styl: 'drzwi' }); }
  // Pod pomostem nad brzegiem basenu stoja slupy, z przerwa na wjazd ciezarowki.
  { const brama = c.doors?.[c.houses.filter(q => !q.low).indexOf(dom)]?.[0] ?? 1e9, n = Math.max(2, Math.round(Math.abs(xs - sciana) / 130)); for (let j = 0; j <= n; j++) { const x = xs + (sciana + 12 * d - xs) * j / n; if (Math.abs(x - brama) < 52) continue; b.slup(x, 200, 1.6, P2 - GR, 4.5); b.zastrzal(x, P2 - 6, 200, 0, -1, 66); if (galeria !== xs && (x - galeria) * d > 4) b.zastrzal(x, P1 - 6, 200, 0, -1, 50); } }
  b.slup(xq - d * 6, k.z0 - 6, 1.6, P2 - GR, 4); b.slup(xs + d * 6, 186, 1.6, P0 - GR, 4);
  let zawor; // Po drugiej stronie obudowy pomost przy glownym zaworze pary prowadzi do hali turbin.
  if (hala) {
    const sc = d > 0 ? hala.x0 : hala.x1 - T, y2 = Math.max(...hala.levels.map(l => l.y), 1.6), rowno = Math.abs(y2 - P2) < 3, brzeg = d > 0 ? sc : sc + T, ZA = 40, ZT = 150, dh = [44, 44 + 2 * POL], dc = [ZT - 5 - 2 * POL, ZT - 5], x0 = xz(ZT, d), kon2 = rowno ? brzeg : xz(ZA, d) + d * 30;
    b.pomost([R(x0, kon2, ZA, ZT)], P2, { poza, belka: 10 }); for (const z of [ZA + 3, ZT - 1]) b.barierka(P2, [[xz(z, d, Rz + 1), z], [kon2, z]]);
    if (!rowno) { const L = Math.max(34, 1.15 * Math.abs(y2 - P2)), xb = kon2 + d * L; b.schody(kon2, xb, dh[0], dh[1], P2, y2); b.pomost([R(xb, brzeg, ZA, ZT)], y2); for (const z of [ZA + 3, ZT - 1]) b.barierka(y2, [[xb, z], [brzeg, z]]); for (const [y, x] of [[P2, kon2 - d], [y2, xb + d]]) b.barierka(y, [[x, ZA + 3], [x, dh[0]]]), b.barierka(y, [[x, dh[1]], [x, ZT - 1]]); for (const z of [ZA + 8, ZT - 8]) b.slup(xb + d * 8, z, 1.6, y2 - GR, 4); }
    for (const x of [x0 + d * 46, kon2 - d * 10]) for (const z of [ZA + 8, ZT - 8]) if (Math.hypot(x - cx, z) > Rz + 12) b.slup(x, z, 1.6, P2 - GR, 4);
    przez(d, P2, ...dc); b.przejscie({ x0: sc, x1: sc + T, z0: dh[0], z1: dh[1], y: y2 }); const m = (dh[0] + dh[1]) / 2, mc = (dc[0] + dc[1]) / 2;
    b.tablica('Hala turbin', sc + (d > 0 ? -3 : T + 3), y2 + WYS + 9, m, { yaw: -d * Math.PI / 2, w: 56, styl: 'drzwi' }); b.tablica('Reaktor', sc + (d > 0 ? T + 3 : -3), y2 + WYS + 9, m, { yaw: d * Math.PI / 2, w: 44, styl: 'drzwi' }); b.tablica('Hala turbin', xz(dc[1], d, Rw) - d * 4, P2 + WYS + 9, mc, { yaw: -d * Math.PI / 2, w: 56, styl: 'drzwi' }); b.tablica('Obudowa reaktora', xz(dc[0], d) + d * 3, P2 + WYS + 9, mc, { yaw: d * Math.PI / 2, w: 74, styl: 'drzwi' });
    zawor = (([x0, x1]) => ({ y: P2, x0, x1, z: ZA + 3 }))(od(xz(ZA + 3, d, Rz + 1), kon2));
  }
  // Nad dachem obudowy idzie pomost, wiec jej mur konczy sie pod nim.
  b.walec(cx, Rw, Rz, con.y0 - 4, con.y1); b.mury.push({ x: cx, z: 0, r: Rz + 14, y0: -20, y1: con.y0 + 1 }); b.strefy.unshift({ kolo: { x: cx, r: Rz }, y0: con.y0, y1: con.y1, obudowa: true });
  // Tablice na barierkach: najpierw to, co stoi w obudowie, potem reszta.
  b.wskazniki([w0, w1, w2, g0, g1, g2, ...(zawor ? [zawor] : [])], przod);
  b.miejsce('reaktor', 'Przed reaktorem', 'Reaktor', v.cx, P1, Z1 + 56, { pitch: 0.12 }); b.miejsce('wytwornica', 'Przed wytwornicą pary', 'Reaktor', sg.cx - 0.2 * sg.hw, P1, Math.min(Z1 + 56, cieciwa(0, Rw - 20)), { pitch: 0.3 });
  b.miejsce('szyb', 'Nad reaktorem', 'Reaktor', xk + d * 26, P2, Z2 + 22, { yaw: d * 0.62, pitch: -0.4 }); b.miejsce('pokrywa', 'Przy pokrywie reaktora', 'Reaktor', xk, h.flange, 0.3 * zk, { yaw: d * (Math.PI / 2 - 0.3), pitch: -0.02 }); if (wysoko) b.miejsce('rura', 'Przy gorącej rurze', 'Reaktor', xm - 20, PR, ZR + 22, { pitch: 0 });
  const po = M.items.find(i => i.kind === 'pump' && i.x0 > con.x0 && i.x1 < con.x1 && i.y1 < P1 + 40); b.miejsce('dno', 'Pod reaktorem, przy pompie obiegowej', 'Reaktor', po ? po.cx + 14 : xm, P0, Z0 + 74, { pitch: 0.1 }); const zr = M.find('quench'); if (zr) { const x = zr.cx - Math.sign(zr.cx - cx) * 0.9 * zr.hw, z = Z0 + 66; b.miejsce('zrzut', 'Przy zbiorniku zrzutowym', 'Reaktor', x, P0, z, { yaw: ku(x, z, zr.cx, 0), pitch: -0.2 }); } if (zawor) b.miejsce('zawory', 'Główny zawór pary', 'Reaktor', (zawor.x0 + zawor.x1) / 2, P2, 96, { pitch: 0.2 });
  b.miejsce('basen', 'Na brzegu basenu', 'Hala paliwa', basen.cx + d * 0.3 * basen.hw, P2, ZB + 9.5, { yaw: d * 0.3, pitch: -0.72 }); const s = M.find('supply'); if (s) b.miejsce('dostawa', 'Dostawa paliwa', 'Hala paliwa', s.cx + d * 60, 1.6, Math.min(200, dom.D - T - 40), { pitch: 0.12 });
  return k;
}

/** Hala turbin: stropy juz w niej sa, brakuje schodow, tablic i drabiny na skraplacz. */
function maszynownia(b, h, przod) {
  const { c } = b, { T } = c, k = h.szyb, a = h.x0 + T, e = h.x1 - T, z1 = h.D - T, y = [1.6, ...h.levels.map(l => l.y).sort((p, q) => p - q)], nad = y.at(-1), M = c.M, t = M.find('turbine'), s = M.find('condenser');
  for (const q of y) if (q > 2) { b.pomost(bez([{ x0: a, x1: e, z0: -z1, z1 }], k ?? { x0: 0, x1: 0, z0: 0, z1: 0 }), q, { bezBryly: true }); if (k) { const bok = k.kier > 0 ? k.x1 + 1 : k.x0 - 1, wej = k.kier > 0 ? k.x0 : k.x1; b.barierka(q, [[wej, k.z0 - 1], [bok, k.z0 - 1], [bok, k.z1]]); } }
  // Skraplacz zajmuje prawie cala szerokosc hali, wiec ze schodow przechodzi sie wzdluz niego galeria, a na jej koncu schodzi drabina. Widac z niej poziom wody.
  let gal, yg = 0; if (k && s) {
    const pod = y.filter(q => q < s.cy).at(-1), nast = y.find(q => q > pod), wys = nast && (nast - pod) / (2 * Math.ceil((nast - pod) / 192)), prawo = k.kier > 0, x0 = prawo ? k.x1 : k.x0, z0 = Math.max(k.z0, przod(s) + 6), dalej = prawo ? Math.min(e - 12, s.x1 + 50) : Math.max(a + 12, s.x0 - 50); if (wys && Math.abs(dalej - x0) > 90 && z0 < k.z1 - 30) {
      yg = pod + wys; const [g0, g1] = od(x0, dalej), xd = dalej - k.kier * 20; b.pomost([{ x0: g0, x1: g1, z0, z1: k.z1 }], yg, { belka: 7 }); b.porecz(yg, g0, g1, z0 + 1, [xd]); b.barierka(yg, [[x0, k.z1 - 1], [dalej - k.kier, k.z1 - 1], [dalej - k.kier, z0 + 1]]); if (z0 > k.z0 + 1) b.barierka(yg, [[x0 + k.kier, k.z0], [x0 + k.kier, z0]]);
      const n = Math.max(1, Math.round((g1 - g0) / 90)); for (let j = 0; j <= n; j++) for (const z of [z0 + 4, k.z1 - 4]) { const x = g0 + 5 + (g1 - g0 - 10) * j / n; if (Math.abs(x - xd) > 16) b.slup(x, z, pod, yg - GR, 3); } b.drabina({ x: xd, z: z0, y0: pod, y1: yg, kier: -1 }); gal = { y: yg, x0: g0, x1: g1, z: z0 + 1 };
    }
  }
  if (k) b.klatka({ x: k.x, kier: k.kier, z1: k.z1, poziomy: y, plyty: false, bok: q => Math.abs(q - yg) < 1 });
  // Drzwi do nastawni sa na przedniej scianie, na poziomie turbiny.
  const xs = h.xs ?? [], prz = xs.slice(0, -1).map((x, n) => [x, xs[n + 1]]).filter(([p, q]) => !k || q < k.x0 - 10 || p > k.x1 + 10), okno = prz.at(k && k.kier < 0 ? 0 : -1) ?? [a, e], x = (okno[0] + okno[1]) / 2; { const s = b.s, z = z1; s.box([x - 17, nad, z - 2], [x + 17, nad + 44, z + 1], DRZWI); for (const d of [-19.5, 17]) s.box([x + d, nad, z - 4], [x + d + 2.5, nad + 47, z + 1], C.frame); s.box([x - 19.5, nad + 44, z - 4], [x + 19.5, nad + 47, z + 1], C.frame); s.box([x - 8, nad + 26, z - 2.6], [x + 8, nad + 38, z - 2], SZYBKA); s.box([x + 11, nad + 18, z - 4], [x + 14, nad + 21, z - 2], C.steel); }
  b.wejscia.push({ x, y: nad, z: z1 - 3, dz: 1, r: 26, do: ['sterownia', 'wejscie'] }); b.tablica('Nastawnia', x, nad + 54, z1 - 5, { yaw: Math.PI, w: 50, styl: 'drzwi' });
  // Na drzwi patrzy sie z kilku krokow, od strony sciany szczytowej, zeby nie stac w maszynie.
  { const px = clamp(x + (x > (a + e) / 2 ? 30 : -30), a + 10, e - 10), pz = z1 - 84; b.miejsce('nastawnia', 'Drzwi do nastawni', 'Hala turbin', px, nad, pz, { yaw: ku(px, pz, x, z1) }); }
  const podlogi = y.map(q => ({ y: q, x0: a, x1: e, z: 0, stoi: 1 })); b.wskazniki(gal ? [gal, ...podlogi] : podlogi, przod);
  const zz = (x, z) => Math.min(z, z1 - 26, k && x > k.x0 - 8 && x < k.x1 + 8 ? k.z0 - 14 : 1e9), obok = (i, z) => zz(i.cx, przod(i) + z);
  // Turbine i generator oglada sie spod przedniej sciany i na ukos, od strony bez schodow: z przodu jest do nich za blisko, zeby zmiescily sie cale.
  const strona = k && k.kier < 0 ? -1 : 1, ukos = (klucz, nazwa, i, bok) => { if (!i) return; const x = clamp(i.cx + strona * bok, a + 18, e - 18), z = z1 - 12; b.miejsce(klucz, nazwa, 'Hala turbin', x, nad, z, { yaw: ku(x, z, i.cx, 0), pitch: Math.atan2((i.y0 + i.y1) / 2 - nad - 34, Math.hypot(x - i.cx, z)) }); };
  ukos('turbina', 'Turbina', t, 130); ukos('generator', 'Generator', M.find('generator'), 85);
  // Od przodu do skraplacza jest na wyciagniecie reki, wiec caly widac dopiero z poziomu pod nim, z tylnego rogu hali.
  if (s) { const l = y.filter(q => q < s.cy).at(-1), x = Math.max(s.x0 - (s.y0 - l < 30 ? 95 : 50), a + 12), z = 9 - z1; b.miejsce('skraplacz', 'Skraplacz', 'Hala turbin', x, l, z, { yaw: ku(x, z, s.cx + 15, 0), pitch: Math.atan2(s.cy + 30 - l - 34, Math.hypot(x - s.cx - 15, z)) }); }
  const d = M.items.find(i => i.kind === 'diesel' && i.cx > a && i.cx < e); b.miejsce('dol', 'Pod turbiną', 'Hala turbin', d ? d.x1 : (a + e) / 2, 1.6, d ? obok(d, 62) : Math.min(z1 - 30, 110), { yaw: d ? 0.45 : 0, pitch: 0.12 });
}

/** Wszystko, po czym chodzi sie w tej elektrowni; `null`, gdy nie ma w niej po czym. */
export function pomosty(c) { const g = kroki(c); for (;;) { const r = g.next(); if (r.done) return r.value; } }
/** To samo po kawalku, zeby miedzy kawalkami mozna bylo oddac watek. */
export function* kroki(c) {
  if (!c.zgodna || !c.houses.length) return null; const b = new Budowa(c), hala = c.houses.find(h => h.kind === 'hall'), con = c.hala && c.M.find('containment'), przod = przody(c);
  for (const h of c.houses) if (!h.low) { b.dom(h); b.brama(h); }
  b.gora = gora(c); const schody = con ? wObudowie(b, przod) : c.hala && isBlock(c.M.find('vessel')) ? przyBloku(b, przod) : null; if (hala) maszynownia(b, hala, przod); if (b.gora && schody) pomostGorny(b, schody); chlodnia(b, c);
  zywe(c, b, przod); szczegoly(b, c); yield; yield* opisy(b, c); return b.gotowe();
}
