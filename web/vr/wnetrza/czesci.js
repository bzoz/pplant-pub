// Czesci, z ktorych sklada sie kazda sala: barierki, schody, zawory, silniki, szafy, lampy. Wymiary w metrach.
import { farba, F, G, TAU, vec, okrag, owal, random } from './forma.js';
const { add, sub, unit, cross, len, dot } = vec, PI = Math.PI;

/** Farby, ktore nie zaleza od elektrowni. */
export const B = {
  stal: farba(0xa2a6a8, { tex: F.szczotka, rough: 0.36, metal: 1, brud: 0.2 }), sruba: farba(0x8a8c8c, { tex: F.gladki, rough: 0.42, metal: 1, brud: 0.4 }), chrom: farba(0xd0d3d5, { tex: F.szczotka, rough: 0.2, metal: 1, brud: 0.05 }),
  oslona: farba(0xbfc3c5, { tex: F.oslona, rough: 0.52, metal: 0.62, brud: 0.06 }), miedz: farba(0xb87b4b, { tex: F.szczotka, rough: 0.35, metal: 1, brud: 0.3 }), ryfel: farba(0x8d9192, { tex: F.ryfel, rough: 0.45, metal: 0.85, brud: 0.5 }), krata: farba(0x8b9093, { tex: F.krata, rough: 0.5, metal: 0.8, brud: 0.2 }),
  beton: farba(0xa8a59c, { tex: F.beton, rough: 0.82, brud: 0.55 }), biel: farba(0xdcdad2, { tex: F.tynk, rough: 0.6, brud: 0.3 }), szary: farba(0x8d9396, { tex: F.gladki, rough: 0.45, brud: 0.3 }), ciemny: farba(0x3a3f43, { tex: F.gladki, rough: 0.5, brud: 0.3 }), czarny: farba(0x17191b, { tex: F.gladki, rough: 0.55, brud: 0.15 }), guma: farba(0x1b1b1c, { tex: F.tynk, rough: 0.85, brud: 0.3 }),
  zolty: farba(0xe0a91c, { tex: F.gladki, rough: 0.42, brud: 0.35 }), czerwony: farba(0xb0281e, { tex: F.gladki, rough: 0.4, brud: 0.3 }), zielony: farba(0x2f7a4a, { tex: F.gladki, rough: 0.42, brud: 0.3 }), niebieski: farba(0x2f5f8f, { tex: F.gladki, rough: 0.42, brud: 0.3 }), pomarancz: farba(0xd9671c, { tex: F.gladki, rough: 0.45, brud: 0.3 }),
  szafa: farba(0xb9beb8, { tex: F.gladki, rough: 0.48, brud: 0.25 }), drewno: farba(0x9a7548, { tex: F.tynk, rough: 0.75, brud: 0.4 }), kable: farba(0x26282b, { tex: F.kable, rough: 0.6, brud: 0.2 }), papier: farba(0xe9e6da, { tex: F.gladki, rough: 0.8, brud: 0.1 }), szklo: farba(0x9fb4b8, { rough: 0.06, brud: 0.05 }),
  ocynk: farba(0xaab0b1, { tex: F.gladki, rough: 0.46, metal: 0.35, brud: 0.22 }), kanal: farba(0xb4babc, { tex: F.szczotka, rough: 0.48, metal: 0.4, brud: 0.12 }), szyna: farba(0x73797c, { tex: F.gladki, rough: 0.4, metal: 0.45, brud: 0.25 }), // stal, ktora nie odbija czarnych plam
  lampa: farba(0xfff4e0, { glow: 1, grupa: G.lampy, brud: 0, rough: 0.3 }), zimna: farba(0xeaf4ff, { glow: 0.9, grupa: G.lampy, brud: 0, rough: 0.3 }), awaryjna: farba(0xffe0a0, { glow: 1, grupa: G.awaryjne, brud: 0, rough: 0.3 }), kogut: farba(0xff7a10, { glow: 1, grupa: G.alarm, brud: 0, rough: 0.25 }), okno: farba(0xd9e8f2, { glow: 0.55, grupa: G.dzien, brud: 0, rough: 0.2 }),
  zielona: farba(0x35e070, { glow: 0.6, grupa: G.stale, brud: 0, rough: 0.3 }), czerwona: farba(0xff3018, { glow: 0.6, grupa: G.stale, brud: 0, rough: 0.3 }), zolta: farba(0xffb020, { glow: 0.6, grupa: G.stale, brud: 0, rough: 0.3 }),
};

/** Rzad srub na czole kolnierza: `c` to plat czola, `p` jego srodek, `d` kierunek na zewnatrz. */
export function sruby(f, c, p, d, R, r, { n = 12, s = 0.018, h = 0.018, farba: m = B.sruba } = {}) {
  const t = unit(d), u = unit(cross(Math.abs(t[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0], t)), v = cross(t, u);
  f.drobne(() => { for (let i = 0; i < n; i++) { const q = TAU * (i + 0.5) / n, x = Math.cos(q), y = Math.sin(q); f.na(c, 0.5 + 0.5 * x * r / R, 0.5 + 0.5 * y * r / R, () => { const o = add(add(p, u, x * r), v, y * r); f.walec(o, add(o, t, h), s, m, { n: 6, kon: [1] }); f.walec(add(o, t, h), add(o, t, h * 1.7), s * 0.55, m, { n: 6, kon: [1] }); }); } });
}
/** Para kolnierzy na rurze o promieniu `r` w punkcie `p` wzdluz `d`. */
export function kolnierz(f, p, d, r, m, { R = r * 1.42 + 0.03, t = Math.max(0.018, r * 0.16), n = Math.max(8, Math.round(TAU * R / 0.11 / 4) * 4) } = {}) {
  const e = unit(d), s = Math.min(0.03, 0.007 + r * 0.09), a = add(p, e, -t - 0.002), b = add(p, e, t + 0.002), N = Math.min(40, Math.max(14, Math.round(R * 50)));
  for (const [q, k] of [[a, 1], [b, -1]]) { const c = f.walec(q, add(q, e, t * k), R, m, { n: N, kon: [0] }); sruby(f, c[1], q, e.map(x => -k * x), R, (R + r) / 2 + 0.004, { n, s, h: s }); }
}
/** Rurociag w izolacji: oslona z blachy, opaski co metr i wsporniki, jesli sa podane. */
export function rurociag(f, pts, r, m, { luk = 3 * r, opaski = 1.05, n, d = 1, step, opaska = B.stal, kon = [0, 1] } = {}) {
  n ??= Math.max(12, Math.min(36, Math.round(10 + r * 34))); const w = f.rura(pts, r, m, { luk, n, d, step, kon }), L = w.s.at(-1);
  if (opaski) f.drobne(() => f.rzadko(0.4, () => { const g = 0.012 + r * 0.03; for (let s = opaski * 0.6; s < L; s += opaski) { const [p, t] = przy(w, s); f.walec(add(p, t, -g), add(p, t, g), r + 0.005, opaska, { n, kon: [] });  } })); return w;
}
/** Punkt i kierunek na drodze po `s` metrach. */
export function przy(w, s) { let i = 0; while (i + 2 < w.s.length && w.s[i + 1] < s) i++; const k = (s - w.s[i]) / (w.s[i + 1] - w.s[i] || 1); return [add(w.p[i], sub(w.p[i + 1], w.p[i]), k), unit(sub(w.p[i + 1], w.p[i]))]; }
/** Kolo reczne o osi `d`. */
export function kolko(f, p, d, R, m, { ram = 5, n = 26 } = {}) {
  const e = unit(d), [yaw, pitch] = [Math.atan2(e[0], e[2]), -Math.asin(e[1])]; f.at(p, () => { const r = R * 0.075 + 0.004, z = R * 0.16; f.obrot(Array.from({ length: 9 }, (_, i) => [R - r + r * Math.cos(-TAU * i / 8), z + r * Math.sin(-TAU * i / 8)]), m, { os: 'z', n, na: -1, d: 0.5, dal: 2 }); f.walec([0, 0, -0.02], [0, 0, 0.05 + R * 0.05], R * 0.16, m, { n: 10 });
    f.rzadko(0.5, () => { for (let i = 0; i < ram; i++) { const q = TAU * i / ram; f.walec([R * 0.12 * Math.cos(q), R * 0.12 * Math.sin(q), 0.012], [(R - r) * Math.cos(q), (R - r) * Math.sin(q), z], r * 0.75, m, { n: 6, kon: [] }); } }); }, { yaw, pitch });
}
/** Zawor na rurze: kadlub, jarzmo i kolo albo silownik. `os`: kierunek rury, `up`: strona wrzeciona. */
export function zawor(f, p, os, r, { up = [0, 1, 0], m = B.szary, kolo = B.czerwony, naped = null, k = 1 } = {}) {
  const a = unit(os), u = unit(sub(up, a.map(x => x * dot(a, up)))), R = r * 1.5 + 0.02, H = (r * 2.3 + 0.12) * k, l = r * 1.7 + 0.05;
  f.walec(add(p, a, -l), p, r * 1.12, m, { n: 18, r1: R, kon: [] }); f.walec(p, add(p, a, l), R, m, { n: 18, r1: r * 1.12, kon: [] }); kolnierz(f, add(p, a, -l), a, r, m); kolnierz(f, add(p, a, l), a, r, m);
  f.walec(p, add(p, u, H * 0.62), R * 0.86, m, { n: 18, kon: [] }); const q = add(p, u, H * 0.62), c = f.walec(q, add(q, u, 0.03 + r * 0.12), R * 1.15, m, { n: 20 }); sruby(f, c[2], add(q, u, 0.03 + r * 0.12), u, R * 1.15, R * 1.0, { n: 8, s: 0.008 + r * 0.04 });
  const t = add(p, u, H * 1.32), s = 0.012 + r * 0.06, w = unit(cross(a, u)); for (const z of [-1, 1]) f.belka(add(q, w, z * R * 0.62), add(t, w, z * R * 0.4), s * 1.4, s * 2.4, m, { up: a, d: 0.5 }); f.walec(q, add(t, u, 0.05 + r * 0.3), s, B.stal, { n: 10 }); f.walec(add(t, u, -s), add(t, u, s * 1.5), R * 0.55, m, { n: 14 });
  if (naped) { // Silownik elektryczny: skrzynka, silnik i male kolo do recznego przestawienia.
    const b = add(t, u, 0.09 + r * 0.25), z = 0.10 + r * 0.42; f.walec(add(t, u, s), add(b, u, z), z * 0.95, naped, { n: 22 }); f.walec(add(b, w, z * 0.5), add(b, w, z * 2.7), z * 0.62, naped, { n: 18 }); f.walec(add(b, w, -z * 0.5), add(b, w, -z * 1.35), z * 0.4, naped, { n: 14 }); kolko(f, add(b, w, -z * 1.35), w.map(x => -x), z * 0.95, B.czarny); f.kula(add(b, u, z), z * 0.32, B.szklo, { n: 12, k: [1, 0.6, 1] });
    return add(b, u, z);
  }
  kolko(f, add(t, u, 0.05 + r * 0.2), u, 0.10 + r * 0.95, kolo, { n: r > 0.15 ? 32 : 22 }); return t;
}
/** Barierka wzdluz lamanej na wysokosci podlogi: slupki, trzy prety i listwa przy podlodze. */
export function barierka(f, pts, { m = B.zolty, h = 1.1, listwa = true, co = 1.5, mur = true, skos = false } = {}) {
  for (let i = 0; i + 1 < pts.length; i++) {
    const a = pts[i], b = pts[i + 1], d = sub(b, a), L = len(d); if (L < 0.05) continue; const n = Math.max(1, Math.round(L / co)), t = unit(d); f.rzadko(0.6, () => {
      for (const y of [h, h * 0.55]) f.walec(add(a, [0, y, 0]), add(b, [0, y, 0]), y === h ? 0.022 : 0.016, m, { n: 8, kon: [] }); for (let k = 0; k <= n; k++) { if (k === n && i + 2 < pts.length) continue; const p = add(a, d, k / n); f.walec(p, add(p, [0, h, 0]), 0.021, m, { n: 8, kon: [] }); f.drobne(() => { f.box([p[0] - 0.045, p[1], p[2] - 0.045], [p[0] + 0.045, p[1] + 0.01, p[2] + 0.045], m); f.kula(add(p, [0, h, 0]), 0.023, m, { n: 8 }); }); }
      if (listwa && !skos) f.belka(add(a, [0, 0.06, 0]), add(b, [0, 0.06, 0]), 0.006, 0.12, m, { up: [0, 1, 0] }); });
    if (mur) sciana(f, a, b, h, 0.05);
  }
}
/** Sama przeszkoda wzdluz odcinka. */
export function sciana(f, a, b, h, g = 0.1) { const d = sub(b, a), L = Math.hypot(d[0], d[2]); f.at([(a[0] + b[0]) / 2, Math.min(a[1], b[1]), (a[2] + b[2]) / 2], () => f.mur([-L / 2, 0, -g], [L / 2, h + Math.abs(d[1]), g]), { yaw: Math.atan2(-d[2], d[0]) }); }
/** Pomost z krat na belkach. */
export function pomost(f, x0, z0, x1, z1, y, { m = B.krata, rama = B.szary, co = 1.2, ryfel = false } = {}) {
  if (ryfel) f.box([x0, y - 0.01, z0], [x1, y, z1], B.ryfel); else f.w('krata', () => { f.plyta([x0, y, z0], [x1 - x0, 0, 0], [0, 0, z1 - z0], [0, 1, 0], m, { d: 0.6 }); }); f.podloga(x0, z0, x1, z1, y);
  f.rzadko(0.4, () => { const h = 0.16; for (const z of [z0, z1]) f.belka([x0, y - 0.01 - h / 2, z], [x1, y - 0.01 - h / 2, z], 0.07, h, rama, { up: [0, 1, 0] }); for (const x of [x0, x1]) f.belka([x, y - 0.01 - h / 2, z0], [x, y - 0.01 - h / 2, z1], 0.07, h, rama, { up: [0, 1, 0] }); const lx = x1 - x0 > z1 - z0, L = lx ? x1 - x0 : z1 - z0, n = Math.round(L / co); f.use = f.use; for (let i = 1; i < n; i++) { const s = (lx ? x0 : z0) + L * i / n; f.belka(lx ? [s, y - 0.07, z0] : [x0, y - 0.07, s], lx ? [s, y - 0.07, z1] : [x1, y - 0.07, s], 0.05, 0.10, rama, { up: [0, 1, 0], kon: false }); } });
}
/** Schody w gore wzdluz +x od (0, 0, 0), szerokie na `w` w z, o wysokosci `H`; dlugosc wynika ze stopni. Zwraca ja. */
export function schody(f, H, w, { m = B.zolty, rama = B.szary, stopien = 0.19, bieg = 0.26, lite = null, porecze = [1, 1] } = {}) {
  const n = Math.max(2, Math.round(H / stopien)), s = H / n, L = bieg * n; f.podloga(0, -w / 2, L, w / 2, 0, { y1: H, os: 'x' });
  f.jak(`stopnie${w}|${n}|${!!lite}`, () => { for (let i = 1; i <= n; i++) { const x = bieg * (i - 1); if (lite) f.box([x, s * (i - 1), -w / 2], [L, s * i, w / 2], lite, { bez: '-y+x' }); else { f.box([x - 0.01, s * i - 0.035, -w / 2 + 0.03], [x + bieg + 0.01, s * i, w / 2 - 0.03], B.ryfel, { d: 0.7 }); f.drobne(() => f.box([x - 0.014, s * i - 0.036, -w / 2 + 0.03], [x + 0.03, s * i + 0.002, w / 2 - 0.03], m, { d: 0.5 })); } } });
  if (!lite) for (const z of [-1, 1]) f.belka([-0.05, 0.03, z * (w / 2)], [L, H + 0.03, z * (w / 2)], 0.03, 0.26, rama, { up: [0, 1, 0] });
  for (const [i, z] of [[0, -1], [1, 1]]) if (porecze[i]) { barierka(f, [[0, 0, z * w / 2], [L, H, z * w / 2]], { m, skos: true, co: 1.1, mur: false }); sciana(f, [0, 0, z * (w / 2 + 0.02)], [L, H, z * (w / 2 + 0.02)], 1.1, 0.03); } return L;
}
/** Drabina ze szczeblami i koszem na sciane z = 0. */
export function drabina(f, H, { m = B.zolty, kosz = true } = {}) {
  f.rzadko(0.5, () => { for (const x of [-0.22, 0.22]) { f.belka([x, 0, 0.2], [x, H + 1, 0.2], 0.05, 0.012, m, { up: [0, 0, 1] }); for (let y = 0.4; y < H; y += 2) f.belka([x, y, 0], [x, y, 0.2], 0.04, 0.008, m); } f.drobne(() => { for (let y = 0.28; y < H; y += 0.28) f.walec([-0.22, y, 0.2], [0.22, y, 0.2], 0.012, m, { n: 6, kon: [] }); }); if (kosz) f.drobne(() => { for (let y = 2.3; y <= H + 0.9; y += 0.8) f.obrot([[0.36, 0], [0.36, 0.04]], m, { o: [0, y, 0.36], n: 12, kat: [-0.45, PI + 0.45] }); for (const a of [0.3, 0.9, 1.57, 2.24, 2.84]) f.belka([0.36 * Math.cos(a), 2.3, 0.36 + 0.36 * Math.sin(a)], [0.36 * Math.cos(a), H + 0.94, 0.36 + 0.36 * Math.sin(a)], 0.035, 0.005, m, { up: [Math.cos(a), 0, Math.sin(a)] }); }); }); f.mur([-0.25, 0, 0], [0.25, H, 0.25]);
}

/** Tabliczka: plytka z napisem. */
export function tabliczka(f, tekst, p, n, w, h, styl = 'tablica', { g = 0.012, up = [0, 1, 0], tlo = null } = {}) {
  const u = unit(cross(up, n)), m = tlo ?? (styl === 'zolta' ? B.zolty : styl === 'czerwona' ? B.czerwony : styl === 'zielona' ? B.zielony : styl === 'niebieska' ? B.niebieski : styl === 'stal' ? B.stal : styl === 'czarna' ? B.czarny : B.papier);
  if (styl !== 'szablon') f.rzadko(0.5, () => f.belka(add(p, u, -w / 2), add(p, u, w / 2), g * 2, h, m, { up })); f.napis(tekst, add(p, unit(n), g + 0.002), n, w * 0.985, h * 0.97, styl, up);
}
/** Manometr na sciance albo rurce; `z` mowi, co pokazuje: numer w stanie i zakres. */
export function zegar(f, p, n, R, z, { up = [0, 1, 0], rurka = true } = {}) {
  const e = unit(n); const t = unit(up), [yaw, pitch] = [Math.atan2(e[0], e[2]), -Math.asin(e[1])];
  f.at(p, () => { f.obrot([[0, 0], [R, 0], [R, R * 0.5], [R * 1.06, R * 0.52], [R * 1.06, R * 0.62], [R * 0.93, R * 0.62], [R * 0.93, R * 0.47]], B.czarny, { os: 'z', n: 28, d: 1.5 }); f.kolo([0, 0, R * 0.48], [0, 0, 1], R * 0.94, B.papier, { n: 28, d: 1.5 }); if (rurka) { f.walec([0, -R * 1.5, R * 0.3], [0, -R * 0.9, R * 0.3], R * 0.12, B.miedz, { n: 8 }); f.walec([0, -R * 1.3, R * 0.3], [0, -R * 1.05, R * 0.3], R * 0.22, B.miedz, { n: 6 }); } }, { yaw, pitch }); f.napis(`@${z.co}|${z.min}|${z.max ?? ''}|${z.jedn}`, add(p, e, R * 0.485), n, R * 1.86, R * 1.86, 'tarcza', up); f.zywy('zegar', add(p, e, R * 0.5), n, { r: R * 0.92, ...z }, t);
}
/** Lampka sygnalowa w oprawce. */
export const lampka = (f, p, n, r, m) => { const e = unit(n); f.walec(p, add(p, e, r * 0.5), r * 1.3, B.chrom, { n: 14, kon: [] }); f.walec(p, add(p, e, r * 0.7), r, m, { n: 12, r1: r * 0.8, kon: [1] }); };

/** Silnik elektryczny lezacy wzdluz +x, od lap w y = 0; `D` to srednica, wal wychodzi w x = 0. */
export function silnik(f, L, D, m, { h = D * 0.56, skrzynka = 1 } = {}) {
  const R = D / 2, r = R * 0.9; f.at([0, h, 0], () => {
    f.obrot([[R * 0.25, 0], [R * 0.8, 0.0], [R * 0.98, D * 0.05], [R * 0.98, D * 0.12], [r, D * 0.12], [r, L * 0.8], [R * 1.0, L * 0.8], [R * 1.0, L * 0.985], [R * 0.93, L], [R * 0.3, L]], m, { os: 'x', n: 32 }); f.walec([-D * 0.35, 0, 0], [f.mocno ? D * 0.02 : 0, 0, 0], R * (f.mocno ? 0.26 : 0.17), B.stal, { n: 14 });
    f.drobne(() => { const n = Math.min(40, Math.round(TAU * R / 0.05)); f.jak(`zebra${L}|${D}`, () => { for (let i = 0; i < n; i++) { const a = TAU * (i + 0.5) / n; if (Math.sin(a) < -0.86) continue; f.at([0, 0, 0], () => f.box([D * 0.14, R * 0.86, -0.004], [L * 0.79, R * 1.0, 0.004], m, { bez: '-y', d: 0.35 }), { pitch: a - PI / 2 }); } }); });
    f.drobne(() => { for (let i = 1; i < 6; i++) f.kolo([L + 0.001, 0, 0], [1, 0, 0], R * (0.3 + 0.11 * i) , B.czarny, { r0: R * (0.255 + 0.11 * i), n: 24, d: 0.3 }); });
    f.box([L * 0.25, R * 0.55, R * 0.72], [L * 0.55, R * 1.02, R * 1.3], m, { faza: 0.008 }); f.walec([L * 0.4, R * 0.56, R * 1.08], [L * 0.4, f.mocno ? -h : R * 0.15, R * 1.08], R * 0.07, B.czarny, { n: 10 });
    f.drobne(() => { f.obrot(Array.from({ length: 9 }, (_, i) => [R * 0.12 + R * 0.04 * Math.cos(-TAU * i / 8), R * 0.04 * Math.sin(-TAU * i / 8)]), B.sruba, { os: 'z', o: [L * 0.45, R * (f.mocno ? 1.06 : 1.12), 0], n: 14, na: -1, d: 0.4 }); });
  });
  for (const z of [-1, 1]) f.box([D * 0.16, 0, z * R * 0.98 - (z > 0 ? R * 0.45 : 0)], [L * 0.74, h - R * 0.55, z * R * 0.98 + (z > 0 ? 0 : R * 0.45)], m, { faza: 0.006 }); f.mur([0, 0, -R], [L, h + R, R]);
}
/** Pompa pozioma z silnikiem na wspolnej ramie; os wzdluz x, srodek ramy w zerze. */
export function pompa(f, { D = 0.7, m = B.niebieski, silnik: ms = B.szary, rama = B.ciemny, cokol = B.beton, nr = null } = {}) {
  const L = D * 5, h = D * 0.95, y = 0.25; f.box([-L * 0.58, 0, -D * 0.8], [L * 0.58, y, D * 0.8], cokol, { faza: 0.02, mur: true }); f.box([-L * 0.54, y, -D * 0.62], [L * 0.54, y + D * 0.16, D * 0.62], rama, { faza: 0.006 }); const Y = y + D * 0.16;
  f.at([D * 0.25, Y, 0], () => silnik(f, D * 2.1, D * 1.05, ms, { h: h * 0.9 })); const c = [-D * 1.3, Y + h * 0.9, 0];
  f.at(c, () => { // Spirala, lozysko i krocce.
    f.obrot([[D * 0.2, -D * 0.42], [D * 0.52, -D * 0.36], [D * 0.68, -D * 0.2], [D * 0.72, 0], [D * 0.68, D * 0.2], [D * 0.52, D * 0.36], [D * 0.2, D * 0.42]], m, { os: 'x', n: 36 }); f.obrot([[D * 0.08, D * 0.3], [D * 0.26, D * 0.4], [D * 0.24, D * 0.95], [D * 0.3, D * 1.0], [D * 0.3, D * 1.08], [D * 0.08, D * 1.08]], m, { os: 'x', n: 24 }); f.walec([D * 0.7, 0, 0], [D * 1.6, 0, 0], D * 0.08, B.stal, { n: 14 });
    f.walec([-D * 0.95, 0, 0], [-D * 0.3, 0, 0], D * 0.3, m, { n: 26 }); kolnierz(f, [-D * 0.95, 0, 0], [1, 0, 0], D * 0.3, m); f.walec([0, 0, D * 0.42], [0, D * 1.05, D * 0.42], D * 0.25, m, { n: 24 }); kolnierz(f, [0, D * 1.05, D * 0.42], [0, 1, 0], D * 0.25, m);
    f.box([-D * 0.2, -h * 0.9, -D * 0.5], [D * 0.2, -D * 0.45, D * 0.5], m, { faza: 0.01 }); });
  f.w('krata', () => f.obrot([[D * 0.26, -D * 0.28], [D * 0.26, D * 0.24]], B.krata, { os: 'x', o: [0, Y + h * 0.9, 0], n: 18, kat: [-PI * 0.62, PI * 0.62], d: 0.5 })); if (nr) tabliczka(f, nr, [D * 1.2, Y + D * 0.12 - D * 0.2, D * 0.625], [0, 0, 1], 0.34, 0.1, 'stal', { g: 0.004 }); return { ssanie: [c[0] - D * 0.97, c[1], 0], tlok: [c[0], c[1] + D * 1.07, D * 0.42] };
}
/** Rzad szaf elektrycznych wzdluz x od zera, przodem do +z. */
export function szafy(f, n, { w = 0.8, h = 2.1, d = 0.6, m = B.szafa, nr = 1, zywe = true, prefiks = 'S' } = {}) {
  f.box([0, 0, 0], [n * w, 0.1, d - 0.03], B.czarny, { bez: '-y+y' }); f.mur([0, 0, 0], [n * w, h, d]);
  for (let i = 0; i < n; i++) f.at([i * w, 0, 0], () => f.jak(`szafa${w}|${h}|${d}|${i % 3}`, () => {
    f.box([0.002, 0.1, 0], [w - 0.002, h, d - 0.02], m, { bez: '-y', faza: 0.004 }); f.box([0.014, 0.115, d - 0.02], [w - 0.014, h - 0.014, d], m, { bez: '-z', faza: 0.005 }); f.drobne(() => { f.box([w - 0.075, h * 0.46, d], [w - 0.045, h * 0.46 + 0.16, d + 0.028], B.czarny, { faza: 0.004, bez: '-z' }); for (const y of [0.35, h - 0.35]) f.walec([0.02, y - 0.05, d + 0.004], [0.02, y + 0.05, d + 0.004], 0.011, B.sruba, { n: 8 }); });
    if (i % 3 !== 1) f.drobne(() => { for (let k = 0; k < 7; k++) f.box([w * 0.28, 0.32 + k * 0.045, d], [w * 0.72, 0.338 + k * 0.045, d + 0.006], B.ciemny, { bez: '-z', d: 0.4 }); });
    if (i % 3 === 0 && zywe) { f.box([w * 0.18, h - 0.52, d], [w * 0.82, h - 0.24, d + 0.004], B.ciemny, { bez: '-z' }); for (let k = 0; k < 4; k++) lampka(f, [w * (0.29 + k * 0.14), h - 0.31, d + 0.004], [0, 0, 1], 0.014, [B.zielona, B.czerwona, B.zolta, B.zielona][k]); f.drobne(() => { for (let k = 0; k < 3; k++) { f.walec([w * (0.32 + k * 0.18), h - 0.44, d + 0.004], [w * (0.32 + k * 0.18), h - 0.44, d + 0.03], 0.02, B.czarny, { n: 14 }); f.box([w * (0.32 + k * 0.18) - 0.005, h - 0.462, d + 0.03], [w * (0.32 + k * 0.18) + 0.005, h - 0.418, d + 0.045], B.czarny); } }); }
  })); for (let i = 0; i < n; i++) tabliczka(f, `${prefiks}-${String(nr + i).padStart(2, '0')}`, [(i + 0.5) * w, h - 0.12, d + 0.002], [0, 0, 1], 0.26, 0.065, 'czarna', { g: 0.003 });
}
/** Koryto kablowe z wiazka kabli wzdluz lamanej z odcinkow prostych. */
export function koryto(f, a, b, w = 0.4, { up = [0, 1, 0] } = {}) {
  const t = unit(sub(b, a)), u = unit(cross(up, t)); f.rzadko(0.4, () => { f.belka(add(a, up, -0.04), add(b, up, -0.04), w, 0.006, B.ocynk, { up }); for (const s of [-1, 1]) f.belka(add(a, u, s * w / 2), add(b, u, s * w / 2), 0.004, 0.09, B.ocynk, { up }); const L = len(sub(b, a)), e = u, n = up, y = 0.015; f.plyta(add(add(a, u, -w * 0.46), up, y), u.map(x => x * w * 0.92), sub(b, a), n, B.kable, { d: 1 }); });
}
/** Lampa dzwonowa `zwis` metrow pod punktem `p`, w ktorym trzyma sie stropu albo belki. */
export function dzwon(f, p, { zwis = 1, r = 0.28, moc = 260, c = [1, 0.93, 0.8], m = B.szary } = {}) {
  f.jak('dzwon' + r, () => { f.at([p[0], p[1] - zwis, p[2]], () => { f.rzadko(0.5, () => { f.walec([0, 0.42, 0], [0, zwis, 0], 0.012, B.ciemny, { n: 6, kon: [] }); f.box([-0.05, zwis - 0.03, -0.05], [0.05, zwis, 0.05], B.ciemny, { bez: '+y' }); f.obrot([[0, 0.45], [0.09, 0.45], [0.10, 0.2], [r * 0.6, 0.1], [r, -0.08], [r * 0.95, -0.08], [r * 0.55, 0.08]], m, { n: 20, na: -1 }); }); f.kolo([0, -0.02, 0], [0, -1, 0], r * 0.84, B.lampa, { n: 16 }); }); });
  f.lampa([p[0], p[1] - zwis - 0.12, p[2]], [0, -1, 0], r * 1.8, r * 1.8, moc, c);
}
/** Oprawa ze swietlowkami: `L` dlugosc wzdluz `os` ('x' albo 'z'), wierzch w `p`; `zwis` to dlugosc pretow, na ktorych wisi pod stropem. */
export function swietlowka(f, p, L = 1.3, { os = 'x', w = 0.28, moc = 60, zwis = 0 } = {}) {
  f.at(p, () => { if (zwis) f.rzadko(0.4, () => { for (const x of [-L * 0.36, L * 0.36]) { f.walec([x, 0, 0], [x, zwis, 0], 0.009, B.ocynk, { n: 6, kon: [] }); f.box([x - 0.04, zwis - 0.012, -0.04], [x + 0.04, zwis, 0.04], B.ocynk, { bez: '+y' }); } }); f.jak(`swietl${L}|${w}`, () => { f.box([-L / 2, -0.07, -w / 2], [L / 2, 0, w / 2], B.biel, { bez: '-y', d: 0.5 }); f.plyta([-L / 2 + 0.015, -0.07, -w / 2 + 0.015], [L - 0.03, 0, 0], [0, 0, w - 0.03], [0, -1, 0], B.zimna, { d: 0.5 }); f.rzadko(0.3, () => { for (const x of [-L / 2, L / 2 - 0.015]) f.box([x, -0.08, -w / 2], [x + 0.015, -0.0, w / 2], B.biel); for (const z of [-w / 2, w / 2 - 0.012]) f.box([-L / 2, -0.08, z], [L / 2, -0.0, z + 0.012], B.biel); }); }); f.lampa([0, -0.1, 0], [0, -1, 0], L, w, moc, [0.92, 0.97, 1]); }, { yaw: os === 'z' ? PI / 2 : 0 });
}
/** Podkladka miedzy sciana a czyms, co na niej wisi: w sali z `f.mocno` nic nie odstaje od sciany. */
const tyl = (f, w, h, { y = 0, g = 0.06, z = 0 } = {}) => { if (f.mocno) f.rzadko(0.3, () => f.box([-w / 2, y - h / 2, z - g], [w / 2, y + h / 2, z], B.szary, { bez: '-z+z' })); };
/** Lampa awaryjna na scianie: dwa reflektorki nad akumulatorem. */
export function awaryjna(f, p, n) { f.at(p, () => { tyl(f, 0.31, 0.19); f.jak('awaryjna', () => { f.box([-0.16, -0.1, 0], [0.16, 0.1, 0.11], B.biel, { faza: 0.01, bez: '-z' }); for (const x of [-0.09, 0.09]) { f.walec([x, 0.12, 0.05], [x, 0.13, 0.13], 0.045, B.czarny, { n: 14 }); f.kolo([x, 0.1301, 0.1305], [0, 0.12, 1], 0.038, B.awaryjna, { n: 12 }); } }); }, { yaw: Math.atan2(n[0], n[2]) }); f.lampa(add(add(p, n, 0.35), [0, 0.12, 0]), unit([n[0], -0.9, n[2]]), 0.2, 0.1, 420, [1, 0.8, 0.5], 'awaryjne'); }
/** Znak wyjscia: zielona skrzynka, swieci zawsze. */
export function wyjscie(f, p, n, { w = 0.6 } = {}) { const u = unit(cross([0, 1, 0], n)); f.belka(add(p, u, -w / 2), add(p, u, w / 2), 0.05, w * 0.36, B.czarny, { up: [0, 1, 0] }); f.at(p, () => tyl(f, w * 0.8, w * 0.2, { z: -0.024 }), { yaw: Math.atan2(n[0], n[2]) }); f.napis('WYJŚCIE', add(p, unit(n), 0.027), n, w * 0.97, w * 0.33, 'wyjscie', undefined, { glow: 0.35, grupa: G.stale }); kogut(f, add(add(p, u, w / 2 + 0.2), unit(n), -0.025), n); }
/** Kogut z syrena na scianie: w czasie alarmu powoli pulsuje bursztynowym swiatlem. */
export function kogut(f, p, n) { const k = add(p, unit(n), 0.13); f.at(p, () => { tyl(f, 0.1, 0.13, { y: -0.13 }); f.box([-0.07, -0.09, 0], [0.07, -0.05, 0.2], B.stal, { bez: '-z' }); f.walec([0, -0.05, 0.13], [0, -0.02, 0.13], 0.062, B.czarny, { n: 16, kon: [1] }); f.walec([0, -0.02, 0.13], [0, 0.075, 0.13], 0.052, B.kogut, { n: 18, r1: 0.045 }); f.kolo([0, 0.0751, 0.13], [0, 1, 0], 0.045, B.kogut, { n: 18 }); f.box([-0.055, -0.2, 0], [0.055, -0.09, 0.07], B.czerwony, { bez: '-z', faza: 0.006 }); }, { yaw: Math.atan2(n[0], n[2]) }); (f.koguty ??= []).push(f.do(k)); }
/** Gasnica na haku z tabliczka. */
export function gasnica(f, p, n) { f.at(p, () => { if (f.mocno) { f.rzadko(0.4, () => { f.box([-0.035, 0.42, -0.05], [0.035, 0.72, 0.024], B.czerwony, { bez: '-z' }); for (const y of [0.46, 0.66]) f.walec([0, y, 0.1], [0, y + 0.025, 0.1], 0.083, B.ciemny, { n: 20 }); }); tyl(f, 0.12, 0.12, { y: 1.3 }); } f.jak('gasnica', () => { f.obrot([[0, 0.28], [0.075, 0.28], [0.08, 0.3], [0.08, 0.74], [0.05, 0.81], [0.026, 0.83], [0.026, 0.87], [0, 0.87]], B.czerwony, { o: [0, 0, 0.1], n: 20 }); f.drobne(() => { f.box([-0.012, 0.87, 0.04], [0.012, 0.89, 0.2], B.czarny); f.box([-0.012, 0.9, 0.06], [0.012, 0.915, 0.21], B.czarny); f.rura([[0.03, 0.86, 0.1], [0.1, 0.84, 0.1], [0.1, 0.5, 0.12]], 0.011, B.guma, { luk: 0.05, n: 8 }); f.walec([0.1, 0.5, 0.12], [0.1, 0.38, 0.12], 0.014, B.czarny, { n: 10, r1: 0.024 }); }); }); tabliczka(f, 'GAŚNICA', [0, 1.3, 0.004], [0, 0, 1], 0.2, 0.2, 'czerwona', { g: 0.003 }); }, { yaw: Math.atan2(n[0], n[2]) }); }
/** Szafka hydrantowa. */
export function hydrant(f, p, n) { f.at(p, () => { f.box([-0.36, 0.7, f.mocno ? -0.05 : 0], [0.36, 1.45, 0.24], B.czerwony, { faza: 0.01, bez: '-z' }); f.box([-0.33, 0.73, 0.24], [0.33, 1.42, 0.252], B.czerwony, { faza: 0.004, bez: '-z' }); f.napis('HYDRANT', [0, 1.25, 0.256], [0, 0, 1], 0.42, 0.14, 'bialy'); f.drobne(() => f.walec([0.27, 1.05, 0.25], [0.27, 1.05, 0.275], 0.022, B.chrom, { n: 12 })); f.mur([-0.36, 0, 0], [0.36, 1.5, 0.25]); }, { yaw: Math.atan2(n[0], n[2]) }); }
/** Telefon zakladowy w budce dzwiekochlonnej. */
export function telefon(f, p, n) { f.at(p, () => { f.slup(owal(-0.36, 1.0, 0.36, 1.95, 0.1), f.mocno ? -0.05 : 0, 0.42, B.zolty, { dziury: [owal(-0.31, 1.05, 0.31, 1.9, 0.07)], bez: '-z' }); f.box([-0.32, 1.04, 0], [0.32, 1.91, 0.03], B.guma, { bez: '-z' }); f.box([-0.11, 1.32, 0.03], [0.11, 1.6, 0.1], B.szary, { faza: 0.01 }); f.box([-0.1, 1.36, 0.1], [-0.045, 1.57, 0.14], B.czarny, { faza: 0.01 }); f.drobne(() => { for (let i = 0; i < 12; i++) f.box([-0.015 + 0.036 * (i % 3), 1.36 + 0.036 * (i / 3 | 0), 0.1], [0.012 + 0.036 * (i % 3), 1.386 + 0.036 * (i / 3 | 0), 0.108], B.papier); }); }, { yaw: Math.atan2(n[0], n[2]) }); }
/** Beczka, skrzynia i wozek: rzeczy, ktore ktos zostawil. */
export const beczka = (f, p, m = B.niebieski) => f.at(p, () => { f.jak('beczka', () => f.obrot([[0, 0.02], [0.27, 0.02], [0.285, 0], [0.285, 0.28], [0.297, 0.3], [0.285, 0.32], [0.285, 0.58], [0.297, 0.6], [0.285, 0.62], [0.285, 0.88], [0.27, 0.88], [0.265, 0.865], [0, 0.865]], m, { n: 26 })); f.drobne(() => f.walec([0.16, 0.86, 0], [0.16, 0.89, 0], 0.03, B.sruba, { n: 8 })); f.slupek([0, 0, 0], 0.3, 0.9); });
export function skrzynia(f, p, [w, h, d], { m = B.drewno, yaw = 0, napis = null } = {}) { f.at(p, () => { f.box([-w / 2, 0.1, -d / 2], [w / 2, h, d / 2], m, { faza: 0.004, mur: true }); f.rzadko(0.5, () => { for (const x of [-w / 2 + 0.06, 0, w / 2 - 0.06]) f.box([x - 0.05, 0, -d / 2], [x + 0.05, 0.1, d / 2], m); for (const z of [-1, 1]) for (const y of [0.16, h - 0.06]) f.box([-w / 2, y - 0.05, z * d / 2], [w / 2, y + 0.05, z * (d / 2 + 0.022)], m); for (const z of [-1, 1]) for (const x of [-w / 2 + 0.05, w / 2 - 0.05]) f.box([x - 0.05, 0.21, z * d / 2], [x + 0.05, h - 0.11, z * (d / 2 + 0.022)], m); }); if (napis) f.napis(napis, [0, h * 0.5, d / 2 + 0.004], [0, 0, 1], w * 0.6, h * 0.3, 'szablon'); }, { yaw }); }
export function wozek(f, p, yaw = 0) { const kola = () => { for (const x of [-0.35, 0.35]) for (const z of [-0.2, 0.2]) { f.walec([x, 0.075, z - 0.02], [x, 0.075, z + 0.02], 0.075, B.guma, { n: 16 }); f.box([x - 0.03, 0.08, z - 0.03], [x + 0.03, 0.2, z - 0.022], B.stal); } }; f.at(p, () => { if (f.mocno) f.rzadko(0.5, kola); f.box([-0.45, 0.82, -0.28], [0.45, 0.85, 0.28], B.czerwony, { faza: 0.008 }); f.box([-0.45, 0.2, -0.28], [0.45, f.mocno ? 0.82 : 0.78, 0.28], B.czerwony, { faza: 0.01 }); f.drobne(() => { for (let i = 0; i < 4; i++) { f.box([-0.42, 0.23 + i * 0.135, 0.28], [0.42, 0.355 + i * 0.135, 0.29], B.czerwony, { faza: 0.004, bez: '-z' }); f.box([-0.2, 0.325 + i * 0.135, 0.29], [0.2, 0.34 + i * 0.135, 0.31], B.stal, { bez: '-z' }); } if (!f.mocno) kola(); f.walec([-0.2, 0.862, 0.05], [0.12, 0.862, -0.08], 0.012, B.chrom, { n: 8 }); f.box([0.18, 0.85, -0.1], [0.36, 0.93, 0.08], B.zolty, { faza: 0.01 }); }); f.rura([[-0.45, 0.8, -0.22], [-0.62, 0.95, -0.22], [-0.62, 0.95, 0.22], [-0.45, 0.8, 0.22]], 0.014, B.chrom, { luk: 0.06, n: 8 }); f.mur([-0.6, 0, -0.3], [0.46, 0.95, 0.3]); }, { yaw }); }
/** Kratownica dachowa od `a` do `b`: pasy, slupki i krzyzulce. */
export function kratownica(f, a, b, h, m, { n = 10, g = 0.2 } = {}) {
  f.rzadko(0.25, () => { const d = sub(b, a), up = [0, 1, 0]; f.dwuteownik(a, b, g, g, m, { t: 0.02 }); f.dwuteownik(add(a, up, h), add(b, up, h), g, g, m, { t: 0.02 }); for (let i = 0; i <= n; i++) { const p = add(a, d, i / n), q = add(p, up, h); f.belka(p, q, g * 0.45, g * 0.45, m, { kon: false }); if (i < n) { const r = add(a, d, (i + 1) / n); f.belka(i % 2 ? q : p, i % 2 ? r : add(r, up, h), g * 0.5, g * 0.5, m, { kon: false }); } } });
}
/** Suwnica pomostowa: dwa dzwigary w poprzek hali od z0 do z1 na szynach w wysokosci `y`, wozek w `zw`, hak na wysokosci `yh`. */
export function suwnica(f, x, z0, z1, y, { zw = 0, yh = y - 4, m = B.zolty, nosnosc = 'NOŚNOŚĆ 250 t', B2 = 3, H = 1.7 } = {}) {
  // Z `f.mocno` kola tocza sie po szynie o wierzchu `y - 0.02`, a wozek po szynach na dzwigarach; dawniej kola tkwily w szynie.
  const M = f.mocno, cz = M ? 0.28 : 0.4, kc = M ? 0.3 : -0.12; f.rzadko(0.5, () => { for (const s of [-1, 1]) { const X = x + s * B2 / 2; f.box([X - 0.35, y, z0], [X + 0.35, y + H, z1], m, { faza: 0.02 }); f.rzadko(0.5, () => { for (let z = z0 + 1; z < z1; z += 2) for (const w of [-1, 1]) f.box([X + w * 0.35, y + 0.06, z - 0.01], [X + w * 0.40, y + H - 0.06, z + 0.01], m); }); barierka(f, [[X + s * 0.95, y + H - 0.35, z0], [X + s * 0.95, y + H - 0.35, z1]], { m, co: 2.4, mur: false }); f.box([X + s * 0.35, y + H - 0.4, z0], [X + s * 1.0, y + H - 0.35, z1], B.ryfel); f.box([X - 0.05, y + H, z0 + 0.4], [X + 0.05, y + H + 0.1, z1 - 0.4], B.stal); }
    for (const z of [z0, z1]) { const s = z === z0 ? 1 : -1; f.box([x - B2 / 2 - 1.4, y + (M ? 0.12 : -0.1), z - cz], [x + B2 / 2 + 1.4, y + (M ? 0.95 : 0.8), z + cz], m, { faza: 0.02 }); for (const w of [-1.1, -0.4, 0.4, 1.1]) f.walec([x + (B2 / 2 + 0.2) * Math.sign(w) + w * 0.5, y + kc, z - 0.12], [x + (B2 / 2 + 0.2) * Math.sign(w) + w * 0.5, y + kc, z + 0.12], 0.32, B.stal, { n: 20 }); }
    const Y = y + H + (M ? 0.2 : 0.12); if (M) for (const s of [-1, 1]) for (const w of [-1.4, 1.4]) f.walec([x + s * B2 / 2 - 0.06, y + H + 0.22, zw + w], [x + s * B2 / 2 + 0.06, y + H + 0.22, zw + w], 0.12, B.ciemny, { n: 16 }); f.box([x - B2 / 2 - 0.3, Y, zw - 1.8], [x + B2 / 2 + 0.3, Y + 0.35, zw + 1.8], m, { faza: 0.02 }); f.walec([x - B2 * 0.42, Y + 0.95, zw - 0.4], [x + B2 * 0.42, Y + 0.95, zw - 0.4], 0.52, B.ciemny, { n: 26 }); f.box([x - B2 * 0.5, Y + 0.35, zw - 1.1], [x - B2 * 0.42, Y + 1.7, zw + 0.3], m); f.box([x + B2 * 0.42, Y + 0.35, zw - 1.1], [x + B2 * 0.5, Y + 1.7, zw + 0.3], m); f.at([x - B2 * 0.3, Y + 0.35, zw + 1.0], () => silnik(f, 1.3, 0.7, B.niebieski)); });
  for (const s of [-1, 1]) tabliczka(f, nosnosc, [x + s * (B2 / 2 + 0.352), y + H * 0.5, (z0 + z1) / 2 + 3 * s], [s, 0, 0], 4.2, 0.62, 'szablon'); 
  f[M ? 'rzadko' : 'z'](M ? 1 : 3, () => { for (const a of [-0.5, -0.2, 0.2, 0.5]) for (const b of [-0.12, 0.12]) f.walec([x + a, yh + 1.1, zw - 0.4 + b], [x + a, y + H + 0.9, zw - 0.4 + b], M ? 0.02 : 0.014, B.ciemny, { n: 5, kon: [], d: 0.1 }); }); /* liny widac z daleka, inaczej hak wisi w powietrzu */ f.at([x, yh, zw - 0.4], () => hak(f, m));
}
/** Zblocze z hakiem; zero jest pod hakiem. */
export function hak(f, m = B.zolty, k = 1) { f.at([0, 0, 0], () => { f.box([-0.7, 0.75, -0.2], [0.7, 1.25, 0.2], m, { faza: 0.04 }); for (const x of [-0.42, 0, 0.42]) f.walec([x - 0.05, 1.1, 0], [x + 0.05, 1.1, 0], 0.34, B.ciemny, { n: 24 }); f.walec([0, 0.55, 0], [0, 0.8, 0], 0.13, B.stal, { n: 16 }); const l = []; for (let i = 0; i <= 14; i++) { const a = -PI / 2 + 0.2 + (PI * 1.42) * i / 14, r = 0.27; l.push([r * Math.cos(-a + 0) * (i > 11 ? 1 : 1), 0.3 + r * Math.sin(-a)]); } f.powloka(l.map(([x, y], i) => { const q = 0.5 + 0.5 * Math.sin(PI * i / 14), w = 0.05 + 0.065 * q, a = Math.atan2(y - 0.3, x); return Array.from({ length: 10 }, (_, j) => { const b = TAU * j / 10; return [x + w * Math.cos(b) * Math.cos(a), y + w * Math.cos(b) * Math.sin(a), w * 0.8 * Math.sin(b)]; }); }), B.ciemny, { r: 1, c: 1 }); }, { k }); }
/** Zbiornik albo wymiennik lezacy wzdluz x, srodek w zerze, na siodlach stojacych na y = -h: betonowy cokol o wysokosci `hc`, blacha z zebrami i nakladka pod plaszczem. `wlaz` dodaje wlaz na dennicy od strony -x albo +x. */
export function lezacy(f, L, R, m, { h = R + 0.6, kol = null, siodla = [-0.32, 0.32], cokol = B.beton, hc = 0.2, sio = B.szary, mur = true, n = 40, wlaz = 0 } = {}) {
  const b = R * 0.42, l = []; for (let i = 0; i <= 8; i++) { const a = PI / 2 * i / 8; l.push([R * Math.sin(a), -L / 2 - b * Math.cos(a)]); } const all = [...l, ...l.map(([r, x]) => [r, -x]).reverse()]; f.obrot(all, m, { os: 'x', n, ostro: 60 });
  f.drobne(() => f.rzadko(0.4, () => { for (let x = -L / 2 + 0.3; x < L / 2; x += 1.1) f.walec([x - 0.012, 0, 0], [x + 0.012, 0, 0], R + 0.004, B.stal, { n, kon: [] }); }));
  if (kol) for (const x of kol) kolnierz(f, [x, 0, 0], [1, 0, 0], R * 0.985, m, { R: R + 0.09, t: 0.055, n: Math.round(R * 44) });
  const Y = -h + hc, luk = (r, k = 10) => Array.from({ length: k + 1 }, (_, i) => { const a = -PI / 2 - 1.02 + 2.04 * i / k; return [r * Math.cos(a), r * Math.sin(a)]; });
  for (const s of siodla) { const x = s * L, w = Math.min(0.3, R * 0.2); f.box([x - w - 0.12, -h, -R * 0.96], [x + w + 0.12, Y, R * 0.96], cokol, { bez: '-y', faza: 0.02 }); f.rzadko(0.6, () => { f.box([x - w, Y, -R * 0.88], [x + w, Y + 0.03, R * 0.88], sio, { bez: '-y' }); // Srodnik, zebra i nakladka.
    f.at([x, 0, 0], () => { f.slup([[-R * 0.84, Y + 0.03], [R * 0.84, Y + 0.03], ...luk(R + 0.004).reverse()], -0.025, 0.025, sio); f.slup([...luk(R + 0.03), ...luk(R - 0.01).reverse()], -w, w, sio, { ostro: 50 }); }, { yaw: PI / 2 }); for (const k of [-0.8, -0.27, 0.27, 0.8]) f.box([x - w * 0.9, Y + 0.03, k * R - 0.015], [x + w * 0.9, -Math.sqrt(1 - k * k) * R - 0.01, k * R + 0.015], sio, { bez: '-y+y' }); }); }
  if (wlaz) { const x = wlaz * (L / 2 + b), k = [wlaz, 0, 0]; f.walec([x - wlaz * 0.2, 0, 0], [x + wlaz * 0.12, 0, 0], 0.3, m, { n: 26, kon: [] }); kolnierz(f, [x + wlaz * 0.15, 0, 0], k, 0.3, m, { R: 0.4, t: 0.03, n: 16 }); f.walec([x + wlaz * 0.18, 0, 0], [x + wlaz * 0.2, 0, 0], 0.4, m, { n: 26, kon: [wlaz > 0 ? 1 : 1] }); f.drobne(() => f.rura([[x + wlaz * 0.2, 0, -0.12], [x + wlaz * 0.28, 0, -0.12], [x + wlaz * 0.28, 0, 0.12], [x + wlaz * 0.2, 0, 0.12]], 0.012, B.sruba, { luk: 0.03, n: 8 })); }
  if (mur) f.mur([-L / 2 - b, -h, -R], [L / 2 + b, R, R]);
}
/** Oscieznica i skrzydlo drzwi w scianie; samo skrzydlo rusza sie osobno, wiec trafia do `drzwi`. */
export function futryna(f, p, n, w, h, { m = B.zolty, g = 0.3 } = {}) {
  f.at(p, () => { for (const s of [-1, 1]) f.box([s * w / 2, 0, -g], [s * (w / 2 + 0.09), h + 0.09, 0.04], m, { faza: 0.006, d: 0.7 }); f.box([-w / 2, h, -g], [w / 2, h + 0.09, 0.04], m, { faza: 0.006, d: 0.7 }); f.box([-w / 2, 0, -g], [w / 2, 0.004, 0.02], B.ryfel, { bez: '-y' }); }, { yaw: Math.atan2(n[0], n[2]) });
}
export { okrag, owal, random };
