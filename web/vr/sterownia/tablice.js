// Tablice i pulpity ustawiane wzdluz lamanej oraz rzedy przyrzadow, ktore same rozkladaja sie na plycie.
import { Place, Face, paint, cross } from './bryla.js';
import { C, fmt, places, reading } from './przyrzady.js';
import { READ, gear, recorder, dialOf, spares } from './pulpit.js';

const black = paint(0x1b1d20, { rough: 0.42, bump: 0.05 });
/**
 * Pulpit wzdluz lamanej `nodes` ([x, z] przedniej krawedzi, od lewego konca), przekroj `profile` to punkty [glebokosc, wysokosc].
 * `mods[i]` to szerokosci modulow i-tego odcinka jako udzialy, a `coat(k)` to farba k-tej scianki przekroju. Oddaje moduly z plytami `f[k]`.
 */
export function run(H, nodes, mods, profile, coat, { dense = () => 0.8, solid = 1.3, block = true, caps = true } = {}) {
  const m = H.mold, seg = nodes.slice(1).map((q, i) => { const p = nodes[i], l = Math.hypot(q[0] - p[0], q[1] - p[1]), u = [(q[0] - p[0]) / l, (q[1] - p[1]) / l]; return { p, l, u, n: [u[1], -u[0]] }; }), mitre = i => { const a = seg[i - 1], b = seg[i]; if (!a || !b) return (a ?? b).n; const s = [a.n[0] + b.n[0], a.n[1] + b.n[1]], k = 2 / (s[0] * s[0] + s[1] * s[1]); return [s[0] * k, s[1] * k]; }, out = [];
  seg.forEach((s, i) => {
    const w = mods[i], sum = w.reduce((a, b) => a + b, 0), M0 = mitre(i), M1 = mitre(i + 1); let t = 0; w.forEach((v, j) => {
      const t0 = t, t1 = t + v / sum; t = t1; const n0 = j ? s.n : M0, n1 = j < w.length - 1 ? s.n : M1, P = (e, n, [d, y]) => [s.p[0] + s.u[0] * s.l * e + n[0] * d, y, s.p[1] + s.u[1] * s.l * e + n[1] * d], one = { f: [], w: s.l * (t1 - t0), P: (e, d, y) => P(t0 + (t1 - t0) * e, [0, 1].map(k => n0[k] + (n1[k] - n0[k]) * e), [d, y]) };
      for (let k = 0; k + 1 < profile.length; k++) { const c = coat(k); one.f.push(c ? m.plate(P(t0, n0, profile[k]), P(t1, n1, profile[k]), P(t1, n1, profile[k + 1]), P(t0, n0, profile[k + 1]), c, { k: dense(k) }) : null); }
      const D = Math.max(...profile.map(q => q[0])), c = [[0, 0], [1, 0], [0, D], [1, D]].map(([e, d]) => one.P(e, d, 0)); H.solid.push([Math.min(...c.map(q => q[0])), 0, Math.min(...c.map(q => q[2])), Math.max(...c.map(q => q[0])), solid, Math.max(...c.map(q => q[2]))]);
      one.n = [s.n[0], 0, s.n[1]]; one.u = [s.u[0], 0, s.u[1]]; if (block) { const o = one.P(0.5, D + 0.3, solid / 2); H.block(new Place(o, one.u, [0, 1, 0], cross(one.u, [0, 1, 0])), one.w, solid, 0.3); } out.push(one);
    });
  });
  if (caps) for (const [i, e] of [[0, 0], [seg.length - 1, 1]]) { const s = seg[i], o = [s.p[0] + s.u[0] * s.l * e, 0, s.p[1] + s.u[1] * s.l * e], n = [s.n[0], 0, s.n[1]], pts = [...profile, [profile.at(-1)[0], 0]].filter((q, k, l) => !k || q[0] !== l[k - 1][0] || q[1] !== l[k - 1][1]), z = [s.u[0] * (e ? 1 : -1), 0, s.u[1] * (e ? 1 : -1)], x = cross([0, 1, 0], z), flip = x[0] * n[0] + x[2] * n[2] < 0, Q = pts.map(q => [flip ? -q[0] : q[0], q[1]]), area = Q.reduce((a, q, k) => { const r = Q[(k + 1) % Q.length]; return a + q[0] * r[1] - r[0] * q[1]; }, 0); m.poly(new Place(o, x, [0, 1, 0], z), area > 0 ? Q : Q.reverse(), coat(-1), { k: 0.8 }); }
  return out;
}
export const seam = (H, f, t = 0.0022, c = 0x2c3330) => H.ink.frame(f, 0.0012, 0.0012, f.w - 0.0012, f.h - 0.0012, t, c, { z: 0.0002 });

/** Tablica okienek alarmowych: najpierw te, ktore cos znacza, a reszta pola to okienka bez obwodu. */
export function annunciator(H, f, x, y, cols, rows, list, { w = 0.158, h = 0.056, gap = 0.006, back = 0xdcd9c8 } = {}) {
  const W = cols * (w + gap) + 0.026, h0 = rows * (h + gap) + 0.026, lid = H.mold.box(f.place.move(x, y, 0.011), W, h0, 0.022, black, { r: 0.003, centre: true, skip: 'z', k: 1 }), g = f.over(lid.Z, 0.022); H.shades.push({ place: f.place.move(x, y), w: W / 2, h: h0 / 2, r: 0.003, soft: 0.02 });
  for (let j = 0; j < rows; j++) for (let i = 0; i < cols; i++) { const a = list[j * cols + i], u = x + (i - (cols - 1) / 2) * (w + gap), v = y + ((rows - 1) / 2 - j) * (h + gap); if (a) H.window(g, u, v, w, h, a, a.level === 2 ? 0xf0604a : a.level === 1 ? 0xf4c64a : 0xf3eedc); else H.put('window', g, u, v, { tint: back, size: [w / 0.08, h / 0.04, 1] }); }
  const spare = cols * rows - list.length; if (spare > 0) H.hit(g, x, y, W, h0, { d: 0.004, passive: true, name: 'Puste okienka czekają na nowe obwody', idle: true }); return h0;
}
/** Kadry mierzone w metrach: ile miejsca zajmuje kazdy rodzaj przyrzadu. */
const WIDE = { tape: 0.235, dial: 0.205, num: 0.26, gear: 0.13, stand: 0.165, knob: 0.062, lamps: 0.05 };
/** Rzad przyrzadow wokol wysokosci `y`: lista par [rodzaj, wielkosc...], rozlozona rowno na szerokosci plyty. */
export function row(H, f, y, items, { x0 = 0.04, x1 = f.w - 0.04, k = 1 } = {}) {
  const wide = items.map(([t, a]) => t === 'posts' ? a.length * 0.066 + 0.02 : t === 'spare' ? a * 0.066 : t === 'gears' ? a.length * 0.125 : WIDE[t]), sum = wide.reduce((a, b) => a + b, 0) * k, gap = (x1 - x0 - sum) / items.length; let x = x0 + gap / 2;
  items.forEach(([t, a, ...b], j) => { const w = wide[j] * k, c = x + w / 2; x += w + gap; if (t === 'tape') recorder(H, f, c, y, 0.205 * k, 0.26 * k, a, b[0] ?? 0x1f3f9c); else if (t === 'dial') dialOf(H, f, c, y + 0.01, 0.175 * k, a, b[0]); else if (t === 'posts') a.forEach((key, i) => post(H, f, c + (i - (a.length - 1) / 2) * 0.066 * k, y, key, { k: 1.55 * k })); else if (t === 'gears') a.forEach((q, i) => gear(H, f, c + (i - (a.length - 1) / 2) * 0.125 * k, y, ...q, 'grip')); else if (t === 'spare') spares(H, f, c - (a - 1) / 2 * 0.066 * k, y, a, 0.066 * k, { type: 'grip', lamps: true, ...b[0] }); else if (t === 'num') { const [s, , unit, d] = READ[a]; H.number(f, c, y, 0.048 * k, 4, { sig: a, dec: d ?? 0, unit, title: s, tint: 0xff6a4a }); } else if (t === 'stand') station(H, f, c, y, a, ...b); });
}
/** Wskaznik pionowy: liczby stoja prosto obok kresek. */
export function post(H, f, x, y, key, { k = 1.5, tint } = {}) {
  const spare = !key, [id, tor] = (key ?? '').split(':'), [title, span, unit, digits] = spare ? ['Rezerwa', [0, 1], '', 1] : READ[id]; H.put('strip', f, x, y, { sig: spare ? '0' : id, span, tint: spare ? 0x77797c : tint ?? C.red, up: true, size: [k, k, k], shade: [0.162 * k, 0.036 * k, 0.002, 0.007] });
  H.later.push((ink, n) => { const [a, b] = typeof span === 'function' ? span(n) : span, g = new Face(f.place.move(x, y), 0.03, 0.16); g.light = () => f.light(x, y); const z = 0.0146 * k, Y = t => (-0.0665 + 0.133 * t) * k, d = places(a, b, digits); for (let j = 0; j <= 25; j++) { const big = j % 5 === 0; ink.line(g, -0.0112 * k, Y(j / 25), (big ? -0.0068 : -0.0088) * k, Y(j / 25), (big ? 0.0008 : 0.0005) * k, 0x202224, { z }); if (big) ink.text(g, fmt(a + (b - a) * j / 25, d), -0.0058 * k, Y(j / 25), 0.0037 * k, { z, align: 'left', room: 0.0112 * k }); } });
  const t = H.tr(title) + (tor ? ` ${tor}` : ''); H.ink.text(f, H.ink.wrap(t, 0.0056, 0.056 * k / 1.5, 2), x, y + 0.081 * k + 0.013, 0.0056, { room: 0.060 * k / 1.5 }); if (unit) H.ink.text(f, unit, x, y - 0.081 * k - 0.007, 0.0056, { color: 0x3a3f41 }); H.hit(f, x, y, 0.036 * k, 0.162 * k, { d: 0.016 * k, passive: true, name: spare ? 'Rezerwa' : t, show: spare ? null : () => `${reading(H.sig.get(id), digits)} ${unit}`, idle: spare });
}
/** Stacyjka regulatora: wskaznik pionowy, lampka automatu i dwa klawisze, ktorych gra nie oddaje graczowi. */
export function station(H, f, x, y, key, name) {
  const lid = H.mold.box(f.place.move(x, y, 0.006), 0.145, 0.27, 0.012, paint(0x33373a, { rough: 0.4, bump: 0.05 }), { r: 0.003, centre: true, skip: 'z', k: 1 }), g = f.over(lid.Z, 0.012), [t, span, unit, digits] = READ[key]; H.shades.push({ place: f.place.move(x, y), w: 0.0725, h: 0.135, r: 0.003, soft: 0.01 }); H.put('strip', g, x - 0.030, y + 0.018, { sig: key, span, tint: C.red, up: true, size: [1.25, 1.25, 1.25] });
  H.later.push((ink, n) => { const [a, b] = typeof span === 'function' ? span(n) : span, q = new Face(g.place.move(x - 0.030, y + 0.018), 0.03, 0.16), d = places(a, b, digits); q.light = () => g.light(x, y); const z = 0.0182, Y = v => (-0.0665 + 0.133 * v) * 1.25; for (let j = 0; j <= 10; j++) { ink.line(q, -0.014, Y(j / 10), j % 2 ? -0.011 : -0.0085, Y(j / 10), 0.0008, 0x202224, { z }); if (j % 2 === 0) ink.text(q, fmt(a + (b - a) * j / 10, d), -0.0072, Y(j / 10), 0.0046, { z, align: 'left', room: 0.014 }); } });
  H.ink.text(g, H.ink.wrap(H.tr(name ?? t), 0.0066, 0.062, 3), x + 0.037, y + 0.098, 0.0066, { color: 0xe8e8e2, room: 0.064 }); H.lamp(g, x + 0.037, y + 0.055, C.green, 'ok'); H.label(g, 'AUTOMAT', x + 0.037, y + 0.036, 0.0052, { color: 0xe8e8e2, room: 0.06 }); for (const [d, s] of [[0.004, '▲'], [-0.034, '▼']]) { H.put('key', g, x + 0.037, y + d, { tint: 0xbfc4c6, size: [1.0, 0.9, 1] }); H.ink.text(g, s, x + 0.037, y + d, 0.008, { z: 0.0096 }); } H.ink.text(g, unit, x - 0.030, y - 0.098, 0.0058, { color: 0xe8e8e2 });
  H.number(g, x, y - 0.118, 0.016, 4, { sig: key, dec: digits ?? 0, unit: '', tint: 0xffa24a, frame: false, z: 0.0006 }); H.hit(g, x, y, 0.145, 0.27, { d: 0.02, passive: true, name: name ?? t, show: () => `${reading(H.sig.get(key), digits)} ${unit}, ${H.tr('steruje automat')}` });
}
/** Biala tabliczka z nazwa nad modulem. */
export const plaque = (H, f, s, x, y, size = 0.017, more) => H.tag(f, s, x, y, size, { back: 0xeceae0, color: 0x1a1c1e, room: f.w * 0.8, ...more });

/** Schemat malowany na tablicach: linie, znaki z lampka, pudelka i strzalki; pierwszy argument kazdej funkcji to numer tablicy. */
export function flow(H, B, coat, o = { z: 0.0006 }) {
  const { ink } = H, wire = 0x1d2124; return {
    line: (k, pts, c, t = 0.0065) => ink.path(B[k], pts, t, c, o), arrow: (k, x, y, c, turn = 0) => ink.sign(B[k], 'arrow', x, y, 0.013, c, { z: 0.0010, turn }),
    box: (k, x0, y0, x1, y1, name, c = wire) => { ink.fill(B[k], x0, y0, x1, y1, 0xdfe3d6, { z: 0.0008 }); ink.frame(B[k], x0, y0, x1, y1, 0.003, c, { z: 0.0010 }); H.label(B[k], name, (x0 + x1) / 2, (y0 + y1) / 2, 0.0078, { room: x1 - x0 - 0.012, z: 0.0014 }); },
    sym: (k, sign, x, y, name, sig, { r = 0.024, c = wire, up = true, turn = 0, words = ['pracuje', 'stoi'] } = {}) => { const f = B[k], d = up ? 1 : -1; ink.fill(f, x - r * 0.95, y - r * 0.7, x + r * 0.95, y + r * 0.7, coat, { z: 0.0008 }); ink.sign(f, sign, x, y, r, c, { z: 0.0011, turn }); H.label(f, name, x, y + d * (r + 0.011), 0.0072, { room: 0.17 }); if (sig) H.lamp(f, x + r + 0.016, y + d * 0.017, C.green, sig); H.hit(f, x, y, 0.09, 0.07, { d: 0.012, passive: true, name, show: sig ? () => H.tr(words[H.sig.get(sig) > 0.5 ? 0 : 1]) : undefined }); },
  };
}
