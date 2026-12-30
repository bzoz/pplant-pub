// Przyrzady sterowni: kazdy rodzaj to jedna siatka powtorzona tyle razy, ile jest sztuk, wiec setki lampek i pokretel to kilkanascie wywolan.
import { Mold, Place, Face, paint, ROLE, RAD, TAU } from './bryla.js';
import { Ink, letterMap } from './pismo.js';
import { Signals } from './sygnaly.js';
import { isEnglish } from '../words.js';
import { K } from '../styl.js';

const FRONT = new Place([0, 0, 0], [1, 0, 0], [0, 0, 1], [0, -1, 0]), O = new Place();
export const C = { black: 0x1d1e20, soot: 0x2b2c2e, chrome: 0xc9ccd0, alu: 0xb4b6b6, cream: 0xe6e0cd, white: 0xe9e9e4, red: 0xc3241c, green: 0x2fa84a, amber: 0xf0a51e, yellow: 0xe8c52a, blue: 0x2d5fa8, ink: 0x1c1f22, bone: 0xd8cfb4 };
const black = paint(C.black, { rough: 0.38 }), chrome = paint(C.chrome, { rough: 0.22, metal: 1 }), alu = paint(C.alu, { rough: 0.38, metal: 1 });
const as = (coat, role, more) => ({ ...coat, role, ...more }), TINT = { glow: 1 }, LENS = paint(0xffffff, { rough: 0.16, role: ROLE.lens });

/** Ksztalty: rozmiar w metrach, przod ku z. `move`: poczatek i koniec ruchu wskazowki albo suwaka, glebokosc klawisza, najnizsze polozenie. `far` to ten sam przyrzad widziany z kilku metrow: bez zaokraglen, ktore bylyby mniejsze od punktu obrazu. */
const SHAPE = {
  // Pokretlo przelacznika: krazek i skrzydelko z biala kreska.
  knob: { move: [130 * RAD, -130 * RAD, 0, 0], build(m) { m.lathe(FRONT, [[0.021, 0], [0.021, 0.0045], [0.019, 0.006], [0.0125, 0.0066]], 14, black); m.box(O.move(0, 0, 0.0145), 0.0105, 0.037, 0.014, as(black, ROLE.turn), { r: 0.0024, centre: true, skip: 'z' }); m.quad(O.move(0, 0, 0.02165), -0.0009, 0.004, 0.0009, 0.0172, paint(C.white, { role: ROLE.turn })); },
    far(m) { m.lathe(FRONT, [[0.021, 0], [0.0205, 0.0052], [0.0125, 0.0066]], 9, black); m.box(O.move(0, 0, 0.0145), 0.0105, 0.037, 0.014, as(black, ROLE.turn), { centre: true, skip: 'z' }); m.quad(O.move(0, 0, 0.0218), -0.0009, 0.004, 0.0009, 0.0172, paint(C.white, { role: ROLE.turn })); } },
  // Stacyjka zachodnia: pistoletowy uchwyt na kwadratowej podstawie.
  grip: { move: [45 * RAD, -45 * RAD, 0, 0], build(m) { m.box(O.move(0, 0, 0.004), 0.048, 0.048, 0.008, as(black, 0), { r: 0.002, centre: true, skip: 'z' }); m.lathe(FRONT, [[0.013, 0.008], [0.013, 0.016], [0.0105, 0.018], [0.0085, 0.026]], 16, black); m.box(O.move(0, 0.006, 0.031), 0.0125, 0.044, 0.013, as(black, ROLE.turn), { r: 0.0045, centre: true }); m.quad(O.move(0, 0, 0.0377), -0.001, 0.012, 0.001, 0.026, paint(C.white, { role: ROLE.turn })); },
    far(m) { m.box(O.move(0, 0, 0.004), 0.048, 0.048, 0.008, as(black, 0), { centre: true, skip: 'z' }); m.lathe(FRONT, [[0.013, 0.008], [0.0095, 0.026]], 8, black); m.box(O.move(0, 0.006, 0.031), 0.0125, 0.044, 0.013, as(black, ROLE.turn), { centre: true, skip: 'z' }); m.quad(O.move(0, 0, 0.0378), -0.001, 0.012, 0.001, 0.026, paint(C.white, { role: ROLE.turn })); } },
  lamp: { build(m) { m.lathe(FRONT, [[0.0092, 0], [0.0090, 0.0040], [0.0062, 0.0046]], 12, chrome); m.lathe(FRONT, [[0.0062, 0.0038], [0.0056, 0.0070], [0.0032, 0.0092], [0, 0.0099]], 10, LENS); },
    far(m) { m.lathe(FRONT, [[0.0091, 0], [0.0062, 0.0046]], 8, chrome); m.lathe(FRONT, [[0.0062, 0.0038], [0.0046, 0.0082], [0, 0.0099]], 7, LENS); } },
  // Klawisz i okienko: jednostkowe, rozciagane do rozmiaru sztuki.
  key: { move: [0, 0, 0.0032, 0], unit: [0.03, 0.03], build(m) { m.box(O.move(0, 0, 0.0022), 0.03, 0.03, 0.0044, black, { r: 0.0008, centre: true, skip: 'z' }); m.box(O.move(0, 0, 0.0055), 0.0256, 0.0256, 0.007, paint(0xffffff, { rough: 0.3, role: ROLE.pressLens }), { r: 0.0013, centre: true, skip: 'z' }); } },
  window: { unit: [0.08, 0.04], build(m) { m.box(O.move(0, 0, 0.0018), 0.08, 0.04, 0.0036, black, { r: 0, centre: true, skip: 'z' }); m.box(O.move(0, 0, 0.0036), 0.0765, 0.0365, 0.0024, paint(0xffffff, { rough: 0.34, role: ROLE.lens }), { r: 0.0008, centre: true, skip: 'z' }); },
    far(m) { m.box(O.move(0, 0, 0.0018), 0.08, 0.04, 0.0036, black, { centre: true, skip: 'zZ' }); m.quad(O.move(0, 0, 0.0036), -0.04, -0.02, 0.04, 0.02, black); m.quad(O.move(0, 0, 0.0047), -0.03825, -0.01825, 0.03825, 0.01825, paint(0xffffff, { rough: 0.34, role: ROLE.lens })); } },
  // Plytka wyboru preta: mala, zaokraglona.
  tile: { move: [0, 0, 0.002, 0], build(m) { m.box(O.move(0, 0, 0.003), 0.0186, 0.0186, 0.006, paint(0xffffff, { rough: 0.32, role: ROLE.pressLens }), { r: 0.0016, centre: true, skip: 'z' }); },
    far(m) { m.box(O.move(0, 0, 0.003), 0.0186, 0.0186, 0.006, paint(0xffffff, { rough: 0.32, role: ROLE.pressLens }), { centre: true, skip: 'z' }); } },
  // Selsyn: polozenie jednego preta na tarczy od 0 do 7 metrow.
  selsyn: { move: [140 * RAD, -140 * RAD, 0, 0], far(m) { this.build(m, 11); }, build(m, N = 18) {
    m.lathe(FRONT, N < 18 ? [[0.0445, 0], [0.0440, 0.0145], [0.0362, 0.0135]] : [[0.0445, 0], [0.0445, 0.012], [0.0415, 0.0162], [0.0365, 0.0140], [0.0362, 0.0105]], N, paint(0xffffff, { rough: 0.34, metal: 0.55, glow: 1 }));
    const c = m.chart(0.07, 0.07), n = m.count, face = paint(0xffffff, { role: ROLE.dial, bump: 1 }); face.layer = [0, 1]; for (let k = 0; k < N; k++) { const a = k / N * TAU, x = Math.cos(a), y = Math.sin(a); m.vert([x * 0.0364, y * 0.0364, 0.0106], [0, 0, 1], [0.5 + x * 0.49, 0.5 + y * 0.49], face, c); } for (let k = 1; k < N - 1; k++) m.i.push(n, n + k, n + k + 1);
    const hand = paint(0x16171a, { rough: 0.6, role: ROLE.turn, bump: 1 }), h = m.chart(0.01, 0.03), q = m.count; for (const [x, y] of [[-0.0021, -0.009], [0.0021, -0.009], [0.0021, 0.006], [0.0003, 0.0315], [-0.0003, 0.0315], [-0.0021, 0.006]]) m.vert([x, y, 0.0122], [0, 0, 1], [0, 0], hand, h); for (let k = 1; k < 5; k++) m.i.push(q, q + k, q + k + 1);
    if (N === 18) m.lathe(FRONT.move(0, 0.0122, 0), [[0.0042, 0.0004], [0, 0.0016]], 8, black);
  } },
  // Wskaznik listwowy: biala skala i suwajacy sie wskaznik.
  strip: { move: [-0.0665, 0.0665, 0, 0], build(m) { m.box(O.move(0, 0, 0.007), 0.160, 0.034, 0.014, black, { r: 0.0018, centre: true, skip: 'z' }); m.quad(O.move(0, 0, 0.01425), -0.0745, -0.0115, 0.0745, 0.0115, paint(0xe9e7dc, { rough: 0.6, bump: 1 })); const p = paint(0xffffff, { rough: 0.5, role: ROLE.slide, glow: 1, bump: 1 }), z = O.move(0, 0, 0.0150); m.quad(z, -0.0009, -0.0115, 0.0009, 0.0105, p); const t = m.chart(0.006, 0.006), n = m.count; for (const [x, y] of [[-0.0034, -0.0115], [0.0034, -0.0115], [0, -0.0042]]) m.vert([x, y, 0.0151], [0, 0, 1], [0, 0], p, t); m.i.push(n, n + 1, n + 2); } },
  // Miernik kwadratowy z osia w dolnym rogu tarczy: poczatek ukladu jest w osi wskazowki.
  meter: { move: [50 * RAD, -50 * RAD, 0, -0.03], build(m) { const y = 0.026; m.box(O.move(0, y, 0.007), 0.104, 0.104, 0.014, black, { r: 0.003, centre: true, skip: 'z' }); m.quad(O.move(0, y, 0.01425), -0.0465, -0.0465, 0.0465, 0.0465, paint(0xefeee6, { rough: 0.6, bump: 1 })); const h = paint(0x1a1a1c, { rough: 0.6, role: ROLE.turn, bump: 1 }), c = m.chart(0.01, 0.06), n = m.count; for (const [x, q] of [[-0.0016, -0.006], [0.0016, -0.006], [0.0004, 0.062], [-0.0004, 0.062]]) m.vert([x, q, 0.0156], [0, 0, 1], [0, 0], h, c); m.i.push(n, n + 1, n + 2, n, n + 2, n + 3); m.box(O.move(0, -0.0135, 0.0158), 0.093, 0.0135, 0.003, black, { r: 0, centre: true, skip: 'z' }); m.lathe(FRONT.move(0, 0.0156, 0), [[0.006, 0], [0.006, 0.0022], [0, 0.003]], 14, black); } },
  // Obudowa rejestratora: papier rysuje sie osobno.
  tape: { unit: [0.17, 0.20], build(m) { m.box(O.move(0, 0, 0.012), 0.17, 0.20, 0.024, paint(0xb9bab4, { rough: 0.42 }), { r: 0.003, centre: true, skip: 'z' }); m.box(O.move(0, 0.006, 0.0245), 0.148, 0.166, 0.002, black, { r: 0, centre: true, skip: 'z' }); m.box(O.move(0.074, -0.088, 0.027), 0.008, 0.010, 0.008, chrome, { r: 0.002, centre: true, skip: 'z' }); } },
  // Duzy przycisk grzybkowy.
  mushroom: { move: [0, 0, 0.007, 0], build(m) { m.lathe(FRONT, [[0.034, 0], [0.034, 0.005], [0.031, 0.007], [0.0245, 0.007], [0.0245, 0.004]], 28, alu); const p = paint(0xffffff, { rough: 0.26, role: ROLE.press, glow: 1 }); m.lathe(FRONT, [[0.0165, 0.003], [0.0165, 0.017], [0.0235, 0.0185], [0.0245, 0.022], [0.0225, 0.0255], [0.014, 0.0278], [0, 0.0285]], 28, p); } },
  // Klapka nad AZ-5: zawias na gornej krawedzi, os obrotu to z ukladu.
  flap: { glass: true, move: [0, -115 * RAD, 0, 0], build(m) { const p = paint(0xd6392c, { rough: 0.1, role: ROLE.turn }), s = 0.086, d = 0.042; m.box(O.move(-d / 2, -s / 2, 0), d, s, 0.092, p, { r: 0.003, centre: true }); } },
  bolt: { far(m) { m.lathe(FRONT, [[0.0042, 0], [0, 0.0020]], 5, alu); }, build(m) { m.lathe(FRONT, [[0.0042, 0], [0.0034, 0.0017], [0, 0.0020]], 7, alu); m.quad(O.move(0, 0, 0.0021), -0.0030, -0.0004, 0.0030, 0.0004, paint(0x3a3b3d)); } },
  // Wskazowka zegara: jednostkowa, w gore, pelny obrot w prawo.
  hand: { move: [0, -TAU, 0, 0], build(m) { m.quad(O, -0.5, -0.16, 0.5, 1, paint(0x17181a, { rough: 0.5, role: ROLE.turn, bump: 0 })); } },
  toggle: { move: [0, 0, 0, 0], build(m) { m.lathe(FRONT, [[0.0075, 0], [0.0075, 0.0025], [0.0052, 0.0028], [0.0052, 0.006]], 6, chrome); m.lathe(new Place([0, 0, 0.005], [1, 0, 0], [0, 0.34, 0.94], [0, -0.94, 0.34]), [[0.0022, 0], [0.0030, 0.014], [0.0026, 0.0165], [0, 0.0175]], 10, chrome); } },
};

/** Bok kostki z przyrzadami i odleglosc, do ktorej maja pelny ksztalt. */
const CELL = 1.5, NEAR = 2.3;
const seat = (face, x, y, up) => { const p = face.place.move(x, y, 0); return up ? p.turn('z', Math.PI / 2) : p; };

export class Hall {
  constructor(THREE, paints, sheet, words) {
    this.THREE = THREE; this.paints = paints; this.tr = words; this.sheet = sheet; this.mold = K ? K.sterownia.nastaw(new Mold()) : new Mold(); this.ink = new Ink(sheet); this.sig = new Signals(paints); this.fleets = {}; this.shades = []; this.digits = []; this.papers = []; this.pages = []; this.hits = []; this.solid = []; this.later = []; this.tapes = []; this.group = new THREE.Group(); this.meshes = {};
  }
  // ---- Stawianie -----------------------------------------------------------------------------------------------
  /** Jedna sztuka przyrzadu. `span` to zakres liczby, od ktorej zalezy ruch: para albo funkcja od zwyklej pracy. */
  put(type, face, x, y, { tint = 0xffffff, sig = '0', span = [0, 1], press = '0', size = [1, 1, 1], up = false, shade = null, place = null } = {}) {
    const p = place ?? seat(face, x, y, up), i = { place: p, face, x, y, tint, sig: this.sig.id(sig), span, press: this.sig.id(press, 0.05), size }; (this.fleets[type] ??= []).push(i); if (shade) this.shades.push({ place: p, w: shade[0] / 2, h: shade[1] / 2, r: shade[2] ?? 0.003, soft: shade[3] ?? 0.006 }); return i;
  }
  /** Miejsce, na ktore mozna wskazac. `show` oddaje aktualna liczbe, a `act` to polecenie. */
  hit(face, x, y, w, h, o, place = null) { const q = { place: place ?? face.place.move(x, y, 0), w, h, d: o.d ?? 0.02, ...o }; this.hits.push(q); return q; }
  /** Napis gracza: w slowniku stoi w jednym wierszu, a przeklad lamie sie na tyle wierszy, ile ma oryginal. */
  say(s) { const n = s.split('\n').length; if (n < 2) return this.tr(s); const flat = s.replaceAll('\n', ' '), e = this.tr(flat); if (e === flat) return s; const out = []; let rest = e.split(' '); for (let k = n; k > 0; k--) { const goal = rest.join(' ').length / k; let line = rest.shift() ?? ''; while (rest.length > k - 1 && (k === 1 || line.length + rest[0].length / 2 < goal)) line += ` ${rest.shift()}`; out.push(line); } return out.join('\n'); }
  label(face, s, x, y, size, o) { return this.ink.text(face, this.say(s), x, y, size, o); }
  /** Plakietka: jasna tabliczka z napisem, przykrecona do plyty. */
  tag(face, s, x, y, size, { room = 0.2, pad = 0.6, back = C.cream, color = C.ink, wide = 0, up = false } = {}) {
    const t = this.say(s), lines = t.split('\n'), w0 = Math.max(...lines.map(l => this.ink.width(l, size))), k = Math.min(1, room / w0), w = Math.max(wide, w0 * k + 2 * pad * size), h = size * k * (1.55 * lines.length + 0.55); this.ink.fill(face, x - w / 2, y - h / 2, x + w / 2, y + h / 2, back, { z: 0.0003 }); this.ink.frame(face, x - w / 2, y - h / 2, x + w / 2, y + h / 2, 0.0004, 0x55534b, { z: 0.0004 }); this.ink.text(face, t, x, y, size * k, { color, z: 0.0006 }); return [w, h];
  }
  lamp(face, x, y, tint, sig, o = {}) { this.put('lamp', face, x, y, { tint, sig, shade: [0.019, 0.019, 0.0095, 0.004] }); if (o.name) this.hit(face, x, y, 0.024, 0.024, { d: 0.012, passive: true, ...o }); }
  knob(face, x, y, o = {}) { this.put(o.type ?? 'knob', face, x, y, { sig: o.sig ?? '0', span: o.span ?? [-1, 1], shade: o.type === 'grip' ? [0.05, 0.05, 0.003, 0.006] : [0.042, 0.042, 0.021, 0.007] }); if (o.name) this.hit(face, x, y, 0.05, 0.05, { d: 0.03, ...o }); }
  /** Bryla, ktora tylko zaslania promien, np. pulpit. */
  block(place, w, h, d) { this.hits.push({ place, w, h, d, wall: true }); }
  key(face, x, y, w, h, tint, sig, o = {}) {
    const press = o.act ? `pr.${o.id ?? this.hits.length}` : '0'; this.put('key', face, x, y, { tint, sig, press, size: [w / 0.03, h / 0.03, 1], shade: [w, h, 0.002, 0.005] }); if (o.label) this.ink.text(face, this.tr(o.label), x, y, o.text ?? Math.min(0.0052, h * 0.24), { room: w * 0.80, z: 0.0096, color: o.color ?? C.ink });
    if (o.name) this.hit(face, x, y, Math.max(w, o.act ? 0.03 : 0), Math.max(h, o.act ? 0.03 : 0), { d: 0.014, press, ...o });
  }
  /** Okienko alarmowe z tablicy: napis bierze z listy `ALARMS`. */
  window(face, x, y, w, h, a, tint, size) { const s = this.say(a.text); this.put('window', face, x, y, { tint: tint ?? [0xe8e4d2, 0xf2c13a, 0xe6402c][a.level], sig: `al.${a.key}`, size: [w / 0.08, h / 0.04, 1] }); if (a.model) this.put('window', face, x, y - h * 0.385, { tint: 0x0a48ff, sig: `first.${a.key}`, size: [w * 0.92 / 0.08, h * 0.17 / 0.04, 1.35] }); this.ink.text(face, s, x, y, size ?? h * 0.17, { room: w * 0.88, z: 0.0052, color: 0x141416 }); this.hit(face, x, y, w, h, { d: 0.008, passive: true, name: s.replace('\n', ' '), show: () => { const t = this.tr(this.sig.get(`al.${a.key}`) > 0.04 ? 'alarm' : 'bez alarmu'); return this.sig.get(`first.${a.key}`) > 0.5 ? `${t}, ${this.tr('od niego się zaczęło')}` : t; }, more: () => a.about?.() }); }
  /** Wskaznik listwowy: `span` jest funkcja od zwyklej pracy albo para; `unit` stoi na skali. */
  strip(face, x, y, { sig, span, unit, name, title, up = false, tint = C.red, digits, steps = 5, show, k: K = 1, text = 0.0046 }) {
    this.put('strip', face, x, y, { sig: sig ?? '0', span, tint, up, size: [K, K, K], shade: up ? [0.036 * K, 0.162 * K, 0.002, 0.007] : [0.162 * K, 0.036 * K, 0.002, 0.007] });
    this.later.push((ink, n) => {
      const [a, b] = typeof span === 'function' ? span(n) : span, f = new Face(seat(face, x, y, up), 0.16, 0.034); f.light = () => face.light(x, y); const z = 0.0146 * K, X = t => (-0.0665 + 0.133 * t) * K, small = steps * 5; for (let k = 0; k <= small; k++) { const big = k % 5 === 0; ink.line(f, X(k / small), 0.0112 * K, X(k / small), (big ? 0.0052 : 0.0078) * K, (big ? 0.0008 : 0.0005) * K, 0x202224, { z }); }
      for (let k = 0; k <= steps; k++) ink.text(f, fmt(a + (b - a) * k / steps, places(a, b, digits)), X(k / steps), 0.0014 * K, 0.0044 * K, { z, align: k === 0 ? 'left' : k === steps ? 'right' : 'center' }); if (unit) ink.text(f, unit, 0.0725 * K, -0.0082 * K, 0.0036 * K, { z, align: 'right', color: 0x55585c });
    }); if (title) up ? this.label(face, title, x, y - 0.088, 0.0052, { room: 0.05 }) : this.label(face, title, x - 0.078 * K, y + 0.0200 * K + text * 0.85, text, { room: 0.156 * K, align: 'left' });
    this.hit(face, x, y, (up ? 0.036 : 0.162) * K, (up ? 0.162 : 0.036) * K, { d: 0.016, passive: true, name: name ?? title, show: show ?? (sig ? () => `${reading(this.sig.get(sig), digits)} ${unit ?? ''}` : null), idle: !sig });
  }
  /** Matryca lampek w czarnej ramie: `sig(k, w)` oddaje nazwe liczby dla kolumny i wiersza (od dolu). */
  matrix(face, x, y, nx, ny, s, { sig, tint, name, show }) {
    const W = nx * s + 0.05, h = ny * s + 0.05, lid = this.mold.box(face.place.move(x, y, 0.009), W, h, 0.018, paint(0x1b1d22, { rough: 0.4 }), { r: 0.003, centre: true, skip: 'z', k: 0.8 }), g = face.over(lid.Z, 0.018); this.shades.push({ place: face.place.move(x, y), w: W / 2, h: h / 2, r: 0.003, soft: 0.02 });
    for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) this.put('window', g, x + (i - (nx - 1) / 2) * s, y + (j - (ny - 1) / 2) * s, { tint: typeof tint === 'function' ? tint(i, j) : tint, sig: sig(i, j), size: [(s - 0.004) / 0.08, (s - 0.004) / 0.04, 1] }); if (name) this.hit(face, x, y, W, h, { d: 0.024, passive: true, name, show }); return g;
  }
  /** Miernik wskazowkowy o boku `s`. */
  meter(face, x, y, s, { sig, span, unit, name, title, digits, steps = 5, red, show }) {
    const k = s / 0.104, oy = y - 0.026 * k; this.put('meter', face, x, oy, { sig: sig ?? '0', span, size: [k, k, k], place: face.place.move(x, oy, 0) }); this.shades.push({ place: face.place.move(x, y, 0), w: s / 2, h: s / 2, r: 0.003, soft: 0.008 });
    this.later.push((ink, n) => {
      const [a, b] = typeof span === 'function' ? span(n) : span, f = new Face(face.place.move(x, oy), s, s); f.light = () => face.light(x, y); const z = 0.0147 * k, R = 0.060 * k, at = (t, r) => { const g = (50 - 100 * t) * RAD; return [-Math.sin(g) * r, Math.cos(g) * r]; }, N = steps * 5;
      for (let j = 0; j <= N; j++) { const big = j % 5 === 0; ink.line(f, ...at(j / N, R), ...at(j / N, R - (big ? 0.009 : 0.005) * k), (big ? 0.0011 : 0.0006) * k, 0x1b1c1e, { z }); if (j < N) ink.line(f, ...at(j / N, R), ...at((j + 1) / N, R), 0.0008 * k, 0x1b1c1e, { z }); }
      if (red !== undefined) { const c = typeof red === 'function' ? red(n) : red, t = (c - a) / (b - a); for (let j = 0; j < 10; j++) ink.line(f, ...at(t + (1 - t) * j / 10, R + 0.0024 * k), ...at(t + (1 - t) * (j + 1) / 10, R + 0.0024 * k), 0.0030 * k, C.red, { z }); }
      for (let j = 0; j <= steps; j++) { const [u, v] = at(j / steps, R - 0.0155 * k); ink.text(f, fmt(a + (b - a) * j / steps, places(a, b, digits)), u, v, 0.0062 * k, { z, room: 0.0136 * k }); } ink.text(f, unit ?? '', 0, 0.022 * k, 0.0072 * k, { z, color: 0x333639 });
    }); if (title) this.label(face, title, x, y - s / 2 - 0.011, 0.0062, { room: s * 1.15 });
    this.hit(face, x, y, s, s, { d: 0.016, passive: true, name: name ?? title, show: show ?? (sig ? () => `${reading(this.sig.get(sig), digits)} ${unit ?? ''}` : null), idle: !sig });
  }
  /** Liczba na wyswietlaczu: `n` cyfr, w tym `dec` po przecinku. */
  number(face, x, y, h, n, { sig, dec = 0, unit, name, title, tint = 0x7dffb0, show, frame = true, z = 0, titleSize = 0.0056 }) {
    const w = h * 0.60, W = n * w + (unit ? h * 1.2 : h * 0.35), id = this.sig.id(sig, 0.15), X0 = x - W / 2 + w * 0.62; if (frame) this.mold.box(face.place.move(x, y, 0.004), W, h * 1.55, 0.008, paint(0x0c0f0e, { rough: 0.32, bump: 0 }), { r: 0.0015, centre: true, skip: 'z', k: 0.5 }); const lift = z || (frame ? 0.0085 : 0.001);
    for (let k = 0; k < n; k++) { const e = n - 1 - k - dec; this.digits.push({ place: face.place.move(X0 + k * w, y, lift), h, sig: id, div: 10 ** e, blank: e > 0 ? 1 : 0, dot: dec && e === 0 ? 1 : 0, tint }); }
    if (unit) this.ink.text(face, unit, X0 + n * w - w * 0.2, y - h * 0.18, h * 0.42, { align: 'left', color: tint, glow: 130, z: lift + 0.0004, room: h * 0.88 }); if (title) this.label(face, title, x, y + h * 0.78 + (titleSize > 0.008 ? 0.012 : 0.0067) + titleSize / 2, titleSize, { room: W * 1.2 });
    if (name || title) this.hit(face, x, y, W, h * 1.5, { d: 0.012, passive: true, name: name ?? title, show: show ?? (() => `${fmt(this.sig.get(sig), dec)} ${unit ?? ''}`) });
  }
  /** Rejestrator z papierem: do dwoch pisakow, kazdy z wlasna skala. */
  tape(face, x, y, w, h, { sig, span, name, title, unit, digits, tint = 0x1f3f9c }) {
    this.put('tape', face, x, y, { size: [w / 0.17, h / 0.20, 1], shade: [w, h, 0.004, 0.010] }); let row = this.tapes.indexOf(sig); if (sig && row < 0) row = this.tapes.push(sig) - 1; if (sig) this.sig.id(sig); const W = w * 0.148 / 0.17, H = h * 0.150 / 0.20;
    this.papers.push({ place: face.place.move(x, y + h * 0.03, 0.0262), face, x, y, w: W, h: H, row, span: span ?? [0, 1], tint });
    this.later.push((ink, n) => { const [a, b] = typeof span === 'function' ? span(n) : span ?? [0, 1], f = new Face(face.place.move(x, y), w, h); f.light = () => face.light(x, y); for (let k = 0; k <= 5; k++) ink.text(f, fmt(a + (b - a) * k / 5, places(a, b, digits)), -W / 2 + W * k / 5, h * 0.03 - H / 2 + 0.0045, 0.0042, { z: 0.0270, align: k === 0 ? 'left' : k === 5 ? 'right' : 'center', color: 0x26343a }); });
    if (title) this.label(face, title, x, y - h / 2 + h * 0.055, 0.0050, { room: w * 0.75, z: 0.0246 }); this.hit(face, x, y, w, h, { d: 0.028, passive: true, name: name ?? title, show: sig ? () => `${reading(this.sig.get(sig), digits)} ${unit ?? ''}` : null, idle: !sig });
  }
  bolts(face, list) { for (const [x, y] of list) this.put('bolt', face, x, y, { shade: [0.009, 0.009, 0.0045, 0.002] }); }
  corners(face, m = 0.018) { this.bolts(face, [[m, m], [face.w - m, m], [m, face.h - m], [face.w - m, face.h - m]]); }
  /** Ekran numer `page` tablicy obrazow; rysuje go `draw(g, w, h)`. */
  screen(face, x0, y0, x1, y1, page, z = 0.001) { this.pages.push({ place: face.place.move((x0 + x1) / 2, (y0 + y1) / 2, z), w: x1 - x0, h: y1 - y0, page }); }

  // ---- Skladanie -----------------------------------------------------------------------------------------------
  /** Siatki gotowe do rysowania; `size` to bok mapy swiatla. */
  finish(size) {
    const { THREE, mold, paints } = this, add = (name, mesh, order = 0) => { mesh.frustumCulled = false; mesh.matrixAutoUpdate = false; mesh.renderOrder = order; mesh.name = name; this.group.add(mesh); this.meshes[name] = mesh; return mesh; };
    mold.pack(size); this.stamp = mold.print(); add('sala', new THREE.Mesh(K ? K.sterownia.przemaluj(mold.geometry(THREE)) : mold.geometry(THREE), paints.room())); paints.u.uSheet.value = letterMap(THREE, this.sheet);
    // Pismo na plytach zna swoje miejsce na mapie swiatla dopiero teraz.
    // Przyrzady stoja w kostkach po poltora metra: `view` rysuje tylko te, ktore widac, a z daleka prostszy ksztalt.
    const cells = new Map(), cell = q => { const k = q.place.o.map(v => Math.floor(v / CELL)).join(); let c = cells.get(k); if (!c) cells.set(k, c = { k, box: new THREE.Box3(), state: 1 }); c.box.expandByPoint(new THREE.Vector3(...q.place.o)); return c; };
    this.kits = {}; for (const [type, list] of Object.entries(this.fleets)) {
      for (const q of list) q.cell = cell(q); list.sort((a, b) => a.cell.k < b.cell.k ? -1 : a.cell.k > b.cell.k ? 1 : 0); const ranges = []; list.forEach((q, i) => { const r = ranges.at(-1); if (r?.c === q.cell) r.b = i + 1; else ranges.push({ c: q.cell, a: i, b: i + 1 }); });
      const s = SHAPE[type], m = new Mold(), w = s.far ? new Mold() : null, src = []; s.build(m); if (w) s.far(w); const g = [m, w].map(q => q && this._instances(q.geometry(THREE, false), list.length)), put = (k, n, f, T = Float32Array) => { const a = new T(n * list.length); list.forEach((q, i) => a.set(f(q), n * i)); const to = g.map(q => { if (!q) return null; const b = new THREE.InstancedBufferAttribute(a.slice(), n, T === Uint8Array); b.setUsage(THREE.DynamicDrawUsage); q.setAttribute(k, b); return b; }), o = { array: a, n, to }; src.push(o); return o; };
      put('iAt', 3, q => q.place.o); put('iTurn', 4, q => q.place.quat()); put('iSize', 3, q => q.size); put('iTint', 4, q => [q.tint >> 16 & 255, q.tint >> 8 & 255, q.tint & 255, 255], Uint8Array); put('iLm', 2, q => q.face ? q.face.light(q.x, q.y) : [0, 0]); const spans = put('iSig', 4, q => [q.sig, 0, 1, q.press]);
      const coat = paints.fleet(s.move ?? [0, 0, 0, 0], s.glass); this.kits[type] = { g, m, list, spans, src, ranges, meshes: g.map((q, k) => q && add(k ? `${type}.far` : type, new THREE.Mesh(q, coat), s.glass ? 6 : 0)) }; if (g[1]) this.kits[type].meshes[1].visible = false;
    } this.cells = [...cells.values()]; for (const c of this.cells) c.box.expandByScalar(0.15);
    const flat = new THREE.PlaneGeometry(1, 1), quads = (list, put) => { const g = this._instances(flat, list.length); for (const [k, n, f] of put) { const a = new Float32Array(n * list.length); list.forEach((q, i) => a.set(f(q), n * i)); g.setAttribute(k, new THREE.InstancedBufferAttribute(a, n)); } return g; }, at = ['iAt', 3, q => q.place.o], turn = ['iTurn', 4, q => q.place.quat()], tint = ['iTint', 4, q => [(q.tint >> 16 & 255) / 255, (q.tint >> 8 & 255) / 255, (q.tint & 255) / 255, 1]];
    if (this.shades.length) { const g = quads(this.shades.map(s => ({ ...s, place: s.place.move(0, 0, 0.00015) })), [at, turn, ['iBox', 4, q => [q.w, q.h, q.r, q.soft]]]); g.setAttribute('position', new THREE.Float32BufferAttribute([-1, 1, 0, 1, 1, 0, -1, -1, 0, 1, -1, 0], 3)); add('cienie', new THREE.Mesh(g, paints.shade()), 1); }
    if (this.digits.length) add('cyfry', new THREE.Mesh(quads(this.digits, [at, turn, tint, ['iSize', 2, q => [q.h, q.h]], ['iSig', 4, q => [q.sig, q.div, q.blank, q.dot]]]), paints.digit()), 3);
    if (this.papers.length) { const g = quads(this.papers, [at, turn, tint, ['iSize', 2, q => [q.w, q.h]], ['iLm', 2, q => q.face.light(q.x, q.y)], ['iSig', 3, q => [Math.max(0, q.row), 0, 1]]]); this.paperSpan = g.getAttribute('iSig'); add('tasmy', new THREE.Mesh(g, paints.paper())); }
    if (this.pages.length) { const p = [], u = [], l = [], i = []; this.pages.forEach((q, k) => { for (const [x, y] of [[0, 0], [1, 0], [1, 1], [0, 1]]) { p.push(...q.place.at((x - 0.5) * q.w, (y - 0.5) * q.h)); u.push(x, 1 - y); l.push(q.page); } i.push(4 * k, 4 * k + 1, 4 * k + 2, 4 * k, 4 * k + 2, 4 * k + 3); }); const g = this.pageGeometry = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(p, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(u, 2)); g.setAttribute('aPage', new THREE.Float32BufferAttribute(l, 1)); g.setIndex(i); }
    this.inked = add('pismo', new THREE.Mesh(this.ink.geometry(THREE), paints.ink()), 2); this.group.matrixAutoUpdate = true; this.add = add;
  }
  /** Ktore kostki widac z oka `eye` w bryle widzenia `f` (uklad sali): zmienia cos tylko wtedy, gdy ktoras kostka zmieni stan. */
  view(eye, f) {
    let moved = false; for (const c of this.cells) { const s = !f.intersectsBox(c.box) ? 0 : c.box.distanceToPoint(eye) < (c.state === 1 ? NEAR + 0.35 : NEAR) ? 1 : 2; if (s !== c.state) { c.state = s; moved = true; } } if (moved) this._sow();
  }
  /** Przepisuje widoczne sztuki do dwoch siatek: dokladnej i prostej. */
  _sow() {
    for (const { g, src, ranges, meshes } of Object.values(this.kits)) { const n = [0, 0]; for (const { c, a, b } of ranges) { if (!c.state) continue; const k = c.state === 2 && g[1] ? 1 : 0; for (const { array, n: w, to } of src) to[k].array.set(array.subarray(a * w, b * w), n[k] * w); n[k] += b - a; }
      for (const k of [0, 1]) if (g[k]) { g[k].instanceCount = n[k]; meshes[k].visible = n[k] > 0; if (n[k]) for (const { n: w, to } of src) { to[k].clearUpdateRanges(); to[k].addUpdateRange(0, n[k] * w); to[k].needsUpdate = true; } } }
  }
  _instances(from, n) { const g = new this.THREE.InstancedBufferGeometry(); g.index = from.index; for (const k in from.attributes) g.setAttribute(k, from.attributes[k]); g.instanceCount = n; return g; }
  /** Skale zaleza od wielkosci elektrowni: konce wskaznikow i liczby na nich powstaja, gdy sala pozna jej moc. */
  scale(n) {
    const { THREE } = this; for (const { list, spans } of Object.values(this.kits)) { list.forEach((q, i) => { const s = typeof q.span === 'function' ? q.span(n) : q.span; spans.array[4 * i + 1] = s[0]; spans.array[4 * i + 2] = s[1]; }); } this._sow();
    if (this.paperSpan) { this.papers.forEach((q, i) => { const s = typeof q.span === 'function' ? q.span(n) : q.span; this.paperSpan.array[3 * i + 1] = s[0]; this.paperSpan.array[3 * i + 2] = s[1]; }); this.paperSpan.needsUpdate = true; }
    const ink = new Ink(this.sheet); for (const f of this.later) f(ink, n); const g = ink.geometry(THREE); if (this.meshes.skale) { this.meshes.skale.geometry.dispose(); this.meshes.skale.geometry = g; } else this.add('skale', new THREE.Mesh(g, this.inked.material), 2);
  }
  /** Wszystko, co rzuca cien albo odbija swiatlo, dla Blendera: takze przyrzady, juz rozstawione. */
  dump() {
    const { mold } = this, out = { p: [...mold.p], i: [...mold.i], l: [...mold.lights(true)], c: [], lit: mold.count, stamp: this.stamp }; for (let v = 0; v < mold.count; v++) out.c.push(mold.c[4 * v], mold.c[4 * v + 1], mold.c[4 * v + 2], mold.m[4 * v], mold.m[4 * v + 3] >> 4, mold.c[4 * v + 3], mold.m[4 * v + 1]);
    for (const [type, { m, list }] of Object.entries(this.kits)) { if (type === 'flap') continue; for (const q of list) { const a = out.p.length / 3, [sx, sy, sz] = q.size; for (let v = 0; v < m.count; v++) { out.p.push(...q.place.at(m.p[3 * v] * sx, m.p[3 * v + 1] * sy, m.p[3 * v + 2] * sz)); const role = m.m[4 * v + 3], own = role >> 4 === 1 || [ROLE.lens, ROLE.pressLens].includes(role & 15), t = [q.tint >> 16 & 255, q.tint >> 8 & 255, q.tint & 255]; out.c.push(...(own ? t : [m.c[4 * v], m.c[4 * v + 1], m.c[4 * v + 2]]), 0, 0, m.c[4 * v + 3], m.m[4 * v + 1]); out.l.push(0, 0); } for (const k of m.i) out.i.push(a + k); } }
    return out;
  }
}
/** Ile miejsc po przecinku potrzebuja liczby na skali od `a` do `b` i sama liczba na dymku. */
export const places = (a, b, d) => { if (d !== undefined) return d; const s = Math.abs(b - a) / 5; return s >= 4 || Number.isInteger(+s.toFixed(4)) ? 0 : s >= 1 || Number.isInteger(+(s * 10).toFixed(3)) ? 1 : 2; };
export const reading = (v, d) => fmt(v, d ?? (Math.abs(v) >= 20 || v === 0 ? 0 : Math.abs(v) >= 2 ? 1 : 2));
export const fmt = (v, d = 0) => { const s = (Number.isFinite(v) ? v : 0).toFixed(d); const t = /^-0(\.0*)?$/.test(s) ? s.slice(1) : s; return isEnglish() ? t : t.replace('.', ','); };
