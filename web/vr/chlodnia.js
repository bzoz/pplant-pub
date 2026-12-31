// Wejscie do chlodni kominowej. Na dworze stoja schody, mostek i sluza w podstawie, a w srodku ta sama chlodnia rosnie do prawdziwej wysokosci: na rysunku jest
// wielokrotnie mniejsza od hali, zeby sie na nim zmiescila. Miary wnetrza sa wiec w prawdziwych jednostkach, a `wSkali` zapisuje je w ukladzie rysunku.
import { tier } from './tier.js';
import { Solid, TAU, paint } from './solid.js';
import { C, person } from './parts.js';
import { GR, BELKA, KRATA, SPOD, PASY } from './pomosty.js';
import { KOMIN, PATRZ, komin, powloka } from './komin.js';

/** Ile metrow ma w srodku chlodnia, ktora na rysunku ma pelna wysokosc. */
const WYSOKA = 90;
const SKRZYDLO = paint(0x2f6f9f, { rough: 0.45, metal: 0.2 }), SZYBKA = paint(0xbfe6ff, { rough: 0.2, glow: 0.05 });

/** Miary chlodni z jej bryly (`tower` w parts.js): promien plaszcza na wysokosci `v` od gory, brzeg basenu, lustro wody i rury zraszajace. */
function miary(c, i) {
  const W = i.hw, H = i.y1 - i.y0, R = v => (W - 8) * (0.62 + 0.38 * ((v - 0.32) / 0.68) ** 2), brzeg = i.y0 + 0.0672 * H + 8, rury = i.sockets[0] ? i.sockets[0].at[1] : i.y0 + H * 0.55;
  return { i, W, H, R, q: WYSOKA * c.M.unit / H, brzeg, woda: brzeg - 2, rury, dol: i.y0 + 0.16 * H, wnetrze: R(0.84) - 11, powloka: y => powloka(R, 1 - (y - i.y0) / H) };
}
/** Stalowe drzwi z oscieznica i lampa; widac je od strony `k` (+1 to z rosnace). */
function drzwi(s, x, y, z, k, w = 26) {
  const B = (x0, x1, y0, y1, a, b, f) => s.box([x + x0, y + y0, z + Math.min(k * a, k * b)], [x + x1, y + y1, z + Math.max(k * a, k * b)], f), h = w / 2;
  B(-h, h, 0, 44, -1, 1.6, SKRZYDLO); for (const d of [-1, 1]) B(Math.min(d * h, d * (h + 3)), Math.max(d * h, d * (h + 3)), 0, 47, -1, 3.4, C.frame); B(-h - 3, h + 3, 44, 47, -1, 3.4, C.frame); B(-h + 5, h - 5, 27, 38, 1.6, 2.2, SZYBKA); B(h - 6, h - 3, 18, 21, 1.6, 4, C.steel); B(-6, 6, 62, 66, 0, 6, C.dark); B(-5, 5, 60, 62, 0, 5, C.lit);
}

/** Schody, mostek i sluza na dworze oraz pomost nad basenem w srodku. */
export function chlodnia(b, c) {
  const i = c.M.find('tower'); if (!i) return; const m = miary(c, i), { W, q } = m, cx = i.cx, { s } = b, g = c.hill, stopa = g ? g.z1 + g.sl : W + 40, Y = m.brzeg + 2, zp = W + 26, POL = 16;
  // Skarpa jest za stroma, zeby na nia wejsc: gracz odbija sie od jej podnoza, a na gore prowadza schody.
  if (g) b.mur(g.x0 - (g.right ? 0 : g.sl - 3), g.x1 + (g.right ? g.sl - 3 : 0), -20, g.top, g.z0 - g.sl + 3, stopa - 3);
  const grunt = z => !g ? 0 : z <= g.z1 ? g.top : Math.max(0, g.top * (stopa - z) / g.sl), k = b.klatka({ x: cx - POL, kier: 1, z1: stopa + 62, poziomy: [0, Y], dno: 0 }), zt = k.z0;
  b.pomost([{ x0: cx - POL, x1: cx + POL, z0: zp - 2, z1: zt }], Y, { belka: 8 }); for (const d of [-1, 1]) b.barierka(Y, [[cx + d * (POL - 1), zp], [cx + d * (POL - 1), zt]]);
  { const n = Math.max(2, Math.ceil((zt - zp) / 60)); for (let j = 0; j <= n; j++) { const z = zp + 6 + (zt - zp - 10) * j / n; for (const d of [-1, 1]) b.slup(cx + d * (POL - 4), z, grunt(z) - 6, Y - GR, 3); } }
  // Sluza: betonowa kostka w podstawie, od basenu az za jego brzeg.
  const zs = m.wnetrze - 3, ks = POL + 1, top = Math.max(Y + 68, m.dol + 6); s.box([cx - ks, i.y0 + 5, zs], [cx + ks, Y + 78 / q, W - 7], C.concrete, { step: 30 }); s.box([cx - ks - 1.5, Y + 78 / q, zs - 1.5], [cx + ks + 1.5, Y + 84 / q, W - 7], C.dark); s.box([cx - ks, Y - 3, W - 7], [cx + ks, top, zp], C.concrete, { step: 30 }); s.box([cx - ks - 2, top, W - 20], [cx + ks + 2, top + 3, zp + 5], C.dark); b.mur(cx - ks, cx + ks, Y - 3, top, zs, zp);
  drzwi(s, cx, Y, zp, 1); b.tablica('Chłodnia', cx, Y + 53.5, zp + 1.6, { w: 30, h: 7, styl: 'drzwi' }); s.box([cx - POL - 3, 55, k.z1 + 6], [cx + POL + 3, 69, k.z1 + 7.6], BELKA); b.tablica('Wejście do chłodni', cx, 62, k.z1 + 8, { w: 36, h: 9, styl: 'drzwi' });
  b.wejscia.push({ x: cx, y: Y, z: zp, dz: -1, do: ['teren', 'prog-chlodni'] });
  b.miejsce('chlodnia', 'Wejście do chłodni', 'Chłodnia', cx - 78, 0, k.z1 + 120, { yaw: -0.42, pitch: 0.34 }); b.miejsce('mostek', 'Wejście do chłodni', 'Chłodnia', cx, Y, zp + 36, { yaw: Math.PI, ukryte: 1 });
  b.strefy.unshift({ kolo: { x: cx, r: W }, y0: m.woda, y1: i.y1, cale: 1, jasno: 1.5, skala: q, sala: 'chlodnia', nazwa: 'Chłodnia' });

  // W srodku: 20 jednostek to metr. Wszystko poza murami trafia do osobnej siatki, ktora ma wlasne swiatlo (`komin.js`).
  const bryly = b.s, k_ = b.k; b.s = new Solid(); b.k = { ...b.k, s: b.s };
  try { b.wSkali(q, () => srodek(b, m, { cx, zs, ks })); } finally { m.bryly = b.s; b.s = bryly; b.k = k_; }
  b.chlodnia = { ...m, x: cx, pas: PAS / q, kolo: (KOLO + 14) / q };
}

/** Polowa pasa bez zraszaczy nad pomostem i promien okraglego pomostu na srodku basenu. */
const PAS = 52, KOLO = 107;
/**
 * Pomost od drzwi na srodek basenu, a nad woda niski zraszacz w ksztalcie podkowy: nad pomostem nic nie wisi, wiec z kazdego miejsca widac wylot.
 * Rura z ciepla woda wchodzi przez plaszcz tam, gdzie na schemacie, i schodzi po scianie. Wielkosc komina widac po drabinie z koszem, lampach, galerii i czlowieku.
 */
function srodek(b, m, { cx, zs, ks }) {
  const { s } = b, { q, i } = m, X = cx * q, rim = m.brzeg * q, F = rim + 10, dno = (i.y0 + 9) * q, z1 = zs * q, w = 24, za = Math.sqrt((KOLO - 3) ** 2 - (w - 1) ** 2), Z = F + 226, r_ = y => m.powloka(y / q) * q, at = (r, a, y) => [X + r * Math.cos(a), y, r * Math.sin(a)];
  const SRUBA = paint(0x9aa7ae, { rough: 0.5 }), RURA = paint(0x8796a0, { rough: 0.5 }), CIEPLA = paint(0xb0654c, { rough: 0.5 }), BETON = paint(0xa5a195, { rough: 0.9 });
  m.zraszacz = Z / q;
  // Pomost: jasna krata, bo swiatlo z wylotu pada prosto na nia.
  b.pomost([{ x0: X - KOLO, x1: X + KOLO, z0: -KOLO, z1: KOLO }], F, { kolo: { x: X, r: KOLO }, belka: 9 }); b.pomost([{ x0: X - w, x1: X + w, z0: za, z1 }], F, { belka: 9 }); for (const d of [-1, 1]) b.barierka(F, [[X + d * (w - 1), za], [X + d * (w - 1), z1]]);
  { const a0 = Math.acos((w - 1) / (KOLO - 3)), n = 22, l = []; for (let j = 0; j <= n; j++) { const a = a0 - (Math.PI + 2 * a0) * j / n; l.push([X + (KOLO - 3) * Math.cos(a), (KOLO - 3) * Math.sin(a)]); } b.barierka(F, l); }
  for (let j = 0; j < 8; j++) { const a = TAU * (j + 0.5) / 8; b.slup(X + 88 * Math.cos(a), 88 * Math.sin(a), dno, F - GR, 5); } for (let z = z1 - 24; z > KOLO + 20; z -= 74) for (const d of [-17, 17]) b.slup(X + d, z, dno, F - GR, 4);
  b.mur(X - ks * q, X + ks * q, dno, F + 200, z1, z1 + 20);

  // ---- Zraszacz: trzy kolektory w podkowe, ramiona z dyszami i slupy, ktore to niosa ------------------------------
  const luk = (r, y, gr, f, n) => { const g = Math.asin(Math.min(0.9, (PAS + 8) / r)), a0 = Math.PI / 2 + g, a1 = Math.PI / 2 - g + TAU; for (let k = 0; k < n; k++) s.cyl(at(r, a0 + (a1 - a0) * k / n, y), at(r, a0 + (a1 - a0) * (k + 1) / n, y), gr, f, { n: 6 }); };
  const zew = r_(Z) - 26, sr = 0.70 * zew, wew = 0.43 * zew, dz = Math.PI / 2 + 0.52, N = 14; luk(zew, Z + 9, 7, CIEPLA, 22); luk(sr, Z - 7, 3, BELKA, 16); luk(wew, Z - 7, 3, BELKA, 12);
  for (let k = 0; k < N; k++) {
    const a = dz + (TAU - 1.04) * k / (N - 1); s.cyl(at(zew + 4, a, Z), at(wew - 6, a, Z), 4.2, RURA, { n: 6 });
    s.with({ keep: true }, () => { for (let r = wew + 6; r < zew - 6; r += tier.light ? 42 : 26) { const [x, y, z] = at(r, a, Z - 9); s.box([x - 1.6, y - 3, z - 1.6], [x + 1.6, y + 6, z + 1.6], SRUBA); } });
    if ([2, 4, 6, 7, 9, 11].includes(k)) { const [x, , z] = at(sr, a, 0); s.box([x - 5, dno, z - 5], [x + 5, Z - 9, z + 5], BETON, { step: 90 }); }
  }
  // Dwa krotkie ramiona przy samym pasie, bo tam podkowa jest szersza niz w srodku.
  for (const d of [-1, 1]) s.cyl(at(zew + 4, Math.PI / 2 + 0.26 * d, Z), at(sr - 4, Math.PI / 2 + 0.38 * d, Z), 4.2, RURA, { n: 6 });
  // Rura zasilajaca: od miejsca, w ktorym wchodzi na schemacie, w dol po scianie do kolektora.
  { const a = Math.PI, y1 = m.rury * q, od_ = y => at(r_(y) * 0.991 - 22, a, y), n = 7, P = Array.from({ length: n + 1 }, (_, k) => od_(Z + 40 + (y1 - Z - 40) * k / n)); for (let k = 0; k < n; k++) s.cyl(P[k], P[k + 1], 17, CIEPLA, { n: 10 }); s.cyl([P[n][0], y1 - 44, P[n][2]], [P[n][0], y1 + 26, P[n][2]], 24, CIEPLA, { n: 10 }); s.cyl(at(r_(y1) - 22, a, y1), at(r_(y1) + 14, a, y1), 34, CIEPLA, { n: 12 }); s.cyl(at(r_(y1) - 14, a, y1), at(r_(y1) + 14, a, y1), 60, SRUBA, { n: 14 }); s.cyl(P[0], at(zew, a, Z + 9), 14, CIEPLA, { n: 10 });
    for (let k = 0; k <= n; k++) { const y = Z + 46 + (y1 - Z - 60) * k / n, c = od_(y), e = at(r_(y) + 2, a, y); s.bar(c, e, 5, BELKA); s.cyl([c[0], y - 2.5, c[2]], [c[0], y + 2.5, c[2]], 20, SRUBA, { n: 10 }); } }

  // ---- To, co daje skale ---------------------------------------------------------------------------------------------
  const G_ = Z + 24, sc = KOMIN.n, ap = Math.cos(Math.PI / sc); m.galeria = G_ / q;
  // Waska galeria dookola plaszcza i drzwi, ktorymi wychodzi sie na zewnetrzna drabine.
  { const r1 = r_(G_) * ap - 1, r0 = r1 - 19; for (let k = 0; k < sc; k++) { const a = TAU * k / sc, e = TAU * (k + 1) / sc, p = [at(r0, a, G_), at(r1, a, G_), at(r1, e, G_), at(r0, e, G_)]; s.one(() => { for (const [y, n, f] of [[0, 1, KRATA], [-4, -1, SPOD]]) { const o = s.n; for (const v of p) s.vertex([v[0], G_ + y, v[2]], [0, n, 0], v[0], v[2], f); s.quad(o, o + 1, o + 2, o + 3); } const c = Math.cos((a + e) / 2), t = Math.sin((a + e) / 2); s.sheet([p[0][0], G_ - 4, p[0][2]], [p[3][0] - p[0][0], 0, p[3][2] - p[0][2]], [0, 4, 0], [-c, 0, -t], PASY); });
      s.with({ keep: true }, () => { for (const h of [11, 21]) s.bar([p[0][0], G_ + h, p[0][2]], [p[3][0], G_ + h, p[3][2]], 1.5, C.rail); s.bar(p[0], [p[0][0], G_ + 21, p[0][2]], 1.5, C.rail); s.bar(at(r0 + 3, a, G_ - 4), at(r1, a, G_ - 20), 2, BELKA); if (k % 4 === 1) s.bar(at(r1, (a + e) / 2, G_ + 48), at(r1 - 7, (a + e) / 2, G_ + 48), 9, C.lit, 4); }); } }
  // Drabina z koszem az pod wylot. Szczebel co 30 cm, a co 9 m spocznik z lampa: im wyzej, tym mniejszy.
  { const A = -Math.PI / 2 + TAU * 1.5 / sc, [co, si] = [Math.cos(A), Math.sin(A)], T = [-si, co], gora = i.y1 * q - 80, os = (y, d, t = 0) => { const r = r_(y) * ap - d; return [X + r * co + t * T[0], y, r * si + t * T[1]]; }, CO = 180, y0 = G_ + 40; m.drabina = [co, si, y0 / q, CO / q]; m.lampy = Math.floor((gora - 20 - y0) / CO);
    s.with({ keep: true }, () => {
      const wezly = []; for (let y = G_; y < gora; y += 90) wezly.push(y); wezly.push(gora); for (let k = 0; k + 1 < wezly.length; k++) for (const t of [-5, 5]) s.bar(os(wezly[k], 8, t), os(wezly[k + 1], 8, t), 1.6, C.rail, 2.4);
      for (let y = G_ + 6; y < gora; y += y > G_ + 500 || tier.light ? 12 : 6) s.bar(os(y, 8, -5), os(y, 8, 5), 1.3, C.steel);
      const kosz = (y, k, n = 5) => os(y, 8 + 16 * Math.sin(Math.PI * k / n), -9 * Math.cos(Math.PI * k / n)), skok = tier.light ? 40 : 24; for (let y = G_ + 46; y < gora; y += skok) for (let k = 0; k < 5; k++) s.bar(kosz(y, k), kosz(y, k + 1), 1.1, C.rail, 2.2); for (const k of [1, 2.5, 4]) for (let j = 0; j + 1 < wezly.length; j++) s.bar(kosz(Math.max(wezly[j], G_ + 46), k), kosz(wezly[j + 1], k), 1.1, C.rail, 1.6);
      for (let y = y0; y < gora - 20; y += CO) { const p = (d, t, h) => { const v = os(y, d, t); return [v[0], y + h, v[2]]; }, f = (a, e, wys, gr, farba) => s.bar(a, e, gr, farba, wys); f(p(12, 12, -4), p(12, 40, -4), 3, 24, KRATA); for (const h of [10, 20]) s.bar(p(23, 12, h), p(23, 40, h), 1.4, C.rail); for (const t of [12, 40]) s.bar(p(23, t, -4), p(23, t, 20), 1.4, C.rail); s.bar(p(23, 40, 20), p(2, 40, 20), 1.4, C.rail); s.bar(p(2, -16, 16), p(13, -16, 20), 2, BELKA); s.bar(p(9, -16, 17), p(17, -16, 17), 7, C.lit, 4); }
    });
    // Drzwi w plaszczu na poziomie galerii i ktos, kto z nich wyszedl.
    const k = 3.5, D = -Math.PI / 2 + TAU * k / sc, dr = (r, t, h) => [X + r * Math.cos(D) - t * Math.sin(D), G_ + h, r * Math.sin(D) + t * Math.cos(D)], R_ = r_(G_) * ap - 1, plyta = (t0, t1, h0, h1, d, f) => { const a = [dr(R_ - d, t0, h0), dr(R_ - d, t1, h0), dr(R_ - d, t1, h1), dr(R_ - d, t0, h1)], n = [-Math.cos(D), 0, -Math.sin(D)]; s.one(() => { const o = s.n; a.forEach((p, j) => s.vertex(p, n, j % 3 ? 1 : 0, j > 1 ? 1 : 0, f)); s.quad(o, o + 1, o + 2, o + 3); }); };
    plyta(-13, 13, 0, 47, 0.6, C.frame); plyta(-10, 10, 0, 43, 1.2, SKRZYDLO); plyta(-6, 6, 27, 38, 1.8, SZYBKA);
    const c = dr(R_ - 9, -26, 0); person({ s, H: 36.4, inside: () => false, M: { items: [], fuel: '', find: () => null } }, c[0], c[1], c[2], -D - Math.PI / 2 + 0.3); }

  // ---- Lampy, drzwi i tablica ------------------------------------------------------------------------------------------
  const lampa = (x, z, dx, dz) => { s.bar([x, F, z], [x, F + 62, z], 2, C.frame); s.bar([x, F + 62, z], [x + dx, F + 64, z + dz], 1.8, C.frame); s.box([x + dx - 4, F + 60, z + dz - 4], [x + dx + 4, F + 63, z + dz + 4], C.lit); }; s.with({ keep: true }, () => { for (const d of [-1, 1]) lampa(X + d * (w - 2), KOLO + 18, -7 * d, 0); for (const a of [0.45, 2.69]) lampa(X + (KOLO - 4) * Math.cos(-a), (KOLO - 4) * Math.sin(-a), -7 * Math.cos(-a), -7 * Math.sin(-a)); });
  s.box([X - ks * q, dno, z1 - 0.8], [X + ks * q, F + 78, z1 - 0.2], BETON); drzwi(s, X, F, z1, -1); b.tablica('Wyjście z chłodni', X, F + 53.5, z1 - 1.6, { yaw: Math.PI, w: 48, h: 8, styl: 'drzwi' }); b.wejscia.push({ x: X, y: F, z: z1, dz: 1, pol: 20, do: ['teren', 'mostek'] });
  { const a = 2.35, x = X + (KOLO - 1) * Math.cos(a), z = (KOLO - 1) * Math.sin(a); for (const d of [-18, 18]) s.box([x + d - 1, F, z - 1.4], [x + d + 1, F + 40, z + 0.4], BELKA); s.box([x - 22.8, F + 21.4, z - 0.4], [x + 22.8, F + 40.6, z + 0.6], C.dark); b.pulpity.push({ id: i.id, nazwa: i.name, x, y: F + 31, z: z + 1, w: 44, h: 17.5 }); }
  // Z progu widac naraz wode, pomost w snopie swiatla i wylot. W goglach nikt nie pochyla glowy za gracza, wiec to samo miejsce ustawia go twarza do snopa.
  const wzrok = { yaw: 0, pitch: PATRZ }; b.miejsce('wchlodni', 'W chłodni', 'Chłodnia', X, F, z1 - 44, wzrok); b.miejsce('prog-chlodni', 'W chłodni', 'Chłodnia', X, F, z1 - 40, { ...wzrok, ukryte: 1 });
  komin(s, m, X);
}
