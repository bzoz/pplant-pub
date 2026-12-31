// Opisy rur w spacerze: tabliczka z nazwa, ktora mowi, co plynie i dokad, i przeplywomierz z zywa liczba z modelu (kg/s), wskazowka i wirnikiem.
// Zadne miejsce nie jest wpisane na sztywno: kandydaci leza na prostych odcinkach rur, a o wyborze decyduje to, co widac z miejsc spaceru i z pomostow.
// Barwe rury i tak bierze sie z tego, co w niej plynie (`otuliny.js`), wiec wzoru wzdluz rury nie ma.
import { paint, ring, vec, GROUP as G, TEX, TAU, USE } from './solid.js';
import { C } from './parts.js';
import { tr, dopisz, poAngielsku } from './words.js';
import { BELKA, clamp } from './pomosty.js';

dopisz({
  'Rura parowa': 'Steam line', 'Wylot turbiny': 'Turbine outlet', 'Woda zasilająca': 'Feed water', 'Ciepła woda do chłodni': 'Warm water to the tower', 'Zimna woda z chłodni': 'Cold water from the tower',
  'Zrzut pary do wody': 'Steam release into water', 'Woda awaryjna': 'Emergency water', 'Woda spod azotu': 'Nitrogen tank water', 'Gorąca woda z reaktora': 'Hot water from the reactor', 'Woda wraca do reaktora': 'Water returns to the reactor',
  'Rura stabilizatora': 'Pressurizer line', 'Para z upustu turbiny': 'Steam bled from the turbine', 'Para między turbinami': 'Steam between the turbines', 'Woda z walczaka': 'Water from the steam drum', 'Woda z parą z kanałów': 'Water and steam from the channels',
  'para do turbiny': 'steam to the turbine', 'para do skraplacza': 'steam to the condenser', 'do reaktora': 'to the reactor', 'do walczaka': 'to the steam drum', 'do wytwornicy pary': 'to the steam generator', 'do skraplacza': 'to the condenser', 'do podgrzewacza': 'to the heater', 'do pompy obiegowej': 'to the circulation pump',
  'ze skraplacza': 'from the condenser', 'z wytwornicy pary': 'from the steam generator', 'z pompy obiegowej': 'from the circulation pump', 'ze stabilizatora': 'from the pressurizer', 'z reaktora': 'from the reactor', 'z walczaka': 'from the steam drum', 'woda w obie strony': 'water flows both ways', 'płynie': 'flowing', 'stoi': 'stopped', 'wstecz': 'reversed',
});
/** Nazwa z listy rol modelu (`role_name`) i drugi wiersz: dokad (`>`) albo skad (`<`) plynie. `wskaznik`: ktore rury sa glowne, od najwazniejszej. */
const ROLE = {
  hot_leg: ['Gorąca woda z reaktora', '>', 1], cold_leg: ['Woda wraca do reaktora', '<', 2], main: ['Rura parowa', '>', 3], feed: ['Woda zasilająca', '>', 4], fall: ['Woda z walczaka', '>', 1], powrot: ['Woda wraca do reaktora', '<'],
  cold: ['Zimna woda z chłodni', '>', 5], hot: ['Ciepła woda do chłodni', '<', 6], injection: ['Woda awaryjna', '>', 7], reserve: ['Woda spod azotu', '>'], exhaust: ['Wylot turbiny', '>'], bypass: ['Obejście turbiny', '>'], relief: ['Zrzut pary do wody', '<'],
  surge: ['Rura stabilizatora', '='], kanaly: ['Woda z parą z kanałów', '>'], bleed: ['Para z upustu turbiny', '>'], cross: ['Para między turbinami', ''],
};
const DO = { boiler: 'do wytwornicy pary', condenser: 'do skraplacza', turbine: 'para do turbiny', low_turbine: 'para do turbiny', heater: 'do podgrzewacza' }, SKAD = { boiler: 'z wytwornicy pary', condenser: 'ze skraplacza', pressurizer: 'ze stabilizatora', vessel: 'z reaktora' };
const PLYTA = paint(0x2b3743, { rough: 0.5, metal: 0.3 }), OPASKA = paint(0x8f9aa3, { rough: 0.45, metal: 0.5 }), OPRAWA = paint(0xc9ced2, { rough: 0.4, metal: 0.5 }), WSKAZ = paint(0xd8281c, { rough: 0.5, glow: 0.35 }), LOPATKA = [paint(0xf2b21a, { rough: 0.5, glow: 0.3 }), paint(0xf4f2ea, { rough: 0.5, glow: 0.3 })], PIASTA = paint(0x1c2430, { rough: 0.5 });
const OKO = 34, ODSTEP = 3.4, NAPIS = 4.4;
/** Wymiary przeplywomierza: plyta, a na niej tarcza i szkielko [x, y, promien] od srodka, liczone jeszcze bez powiekszenia `POW`. Tyle samo ma obrazek z `wnetrza/wskazniki.js`. */
const POW = 1.12; export const ZEGAR = { w: 44 * POW, h: 35 * POW, tarcza: [-9.6, -0.7, 8.9], szklo: [11.8, -0.7, 6.8], od: 210, kat: 240 };

// ---- Co skad widac ---------------------------------------------------------------------------------------------

/** Trojkaty elektrowni i pomostow w siatce szescianow: czy miedzy dwoma punktami nic nie stoi i czy w prostopadloscianie jest pusto. Cienkie prety barierek licza sie osobno. */
class Zaslony {
  constructor(bryly, box) {
    const E = this.E = 44, [x0, y0, z0, x1, y1, z1] = box, n = this.n = [Math.ceil((x1 - x0) / E), Math.ceil((y1 - y0) / E), Math.ceil((z1 - z0) / E)], T = [], cienkie = []; this.o = [x0, y0, z0];
    for (const s of bryly) { const P = s.place, I = s.tris; for (let t = 0; t < s.m; t++) {
      if (s.use[t] === USE.far) continue; const a = 3 * I[3 * t], b = 3 * I[3 * t + 1], c = 3 * I[3 * t + 2]; if (s.parts[s.part[a / 3]]?.hidden) continue;
      if (Math.max(P[a], P[b], P[c]) < x0 || Math.min(P[a], P[b], P[c]) > x1 || Math.max(P[a + 2], P[b + 2], P[c + 2]) < z0 || Math.min(P[a + 2], P[b + 2], P[c + 2]) > z1 || Math.min(P[a + 1], P[b + 1], P[c + 1]) > y1) continue;
      cienkie.push(s.use[t] === USE.tiny ? 1 : 0); for (const q of [a, b, c]) T.push(P[q], P[q + 1], P[q + 2]);
    } }
    // Od razu prostopadloscian kazdego trojkata: na nim stoja obie proby i podzial na szesciany.
    const V = this.V = Float32Array.from(T), m = this.m = V.length / 9, P = this.P = new Float32Array(6 * m), ile = new Int32Array(n[0] * n[1] * n[2] + 1); for (let t = 0; t < m; t++) for (let a = 0; a < 3; a++) { const p = V[9 * t + a], q = V[9 * t + 3 + a], s = V[9 * t + 6 + a]; P[6 * t + a] = Math.min(p, q, s); P[6 * t + 3 + a] = Math.max(p, q, s); }
    const kom = (v, a) => clamp(Math.floor((v - this.o[a]) / E), 0, n[a] - 1), kazda = f => { for (let t = 0; t < m; t++) { const q = 6 * t, i0 = kom(P[q], 0), i1 = kom(P[q + 3], 0), j0 = kom(P[q + 1], 1), j1 = kom(P[q + 4], 1), k0 = kom(P[q + 2], 2), k1 = kom(P[q + 5], 2); for (let k = k0; k <= k1; k++) for (let j = j0; j <= j1; j++) for (let i = i0; i <= i1; i++) f((k * n[1] + j) * n[0] + i, t); } };
    kazda(q => ile[q + 1]++); for (let q = 1; q < ile.length; q++) ile[q] += ile[q - 1]; const w = Int32Array.from(ile), L = this.L = new Int32Array(ile.at(-1)); kazda((q, t) => { L[w[q]++] = t; }); this.od = ile; this.cienkie = Uint8Array.from(cienkie); this.byl = new Int32Array(m); this.nr = 0; this.kom = kom;
  }
  /** Czy odcinek z `a` do `b` niczego nie przecina; koncowki po jednej jednostce sie nie licza, a prety barierek tylko z `prety`. */
  wolne(a, b, prety = false) {
    const { V, E, n, o, od, L, byl, cienkie, kom } = this, a0 = a[0], a1 = a[1], a2 = a[2], d0 = b[0] - a0, d1 = b[1] - a1, d2 = b[2] - a2, e0 = 1 / Math.hypot(d0, d1, d2), e1 = 1 - e0, nr = ++this.nr, pas = (d, a, i, c) => Math.abs(d) < 1e-9 ? 1e9 : (o[i] + (c + (d > 0 ? 1 : 0)) * E - a) / d;
    let i = kom(a0, 0), j = kom(a1, 1), k = kom(a2, 2), t0 = pas(d0, a0, 0, i), t1 = pas(d1, a1, 1, j), t2 = pas(d2, a2, 2, k);
    for (;;) {
      const q = (k * n[1] + j) * n[0] + i; for (let e = od[q], f = od[q + 1]; e < f; e++) {
        const t = L[e]; if (byl[t] === nr || !prety && cienkie[t]) continue; byl[t] = nr; const v = 9 * t, ax = V[v], ay = V[v + 1], az = V[v + 2], ux = V[v + 3] - ax, uy = V[v + 4] - ay, uz = V[v + 5] - az, wx = V[v + 6] - ax, wy = V[v + 7] - ay, wz = V[v + 8] - az;
        const px = d1 * wz - d2 * wy, py = d2 * wx - d0 * wz, pz = d0 * wy - d1 * wx, det = ux * px + uy * py + uz * pz; if (Math.abs(det) < 1e-6) continue; const sx = a0 - ax, sy = a1 - ay, sz = a2 - az, u = (sx * px + sy * py + sz * pz) / det; if (u < 0 || u > 1) continue;
        const qx = sy * uz - sz * uy, qy = sz * ux - sx * uz, qz = sx * uy - sy * ux, w = (d0 * qx + d1 * qy + d2 * qz) / det; if (w < 0 || u + w > 1) continue; const s = (wx * qx + wy * qy + wz * qz) / det; if (s > e0 && s < e1) return false;
      }
      if (t0 < t1 && t0 < t2) { if (t0 > 1) return true; i += d0 > 0 ? 1 : -1; if (i < 0 || i >= n[0]) return true; t0 += E / Math.abs(d0); } else if (t1 < t2) { if (t1 > 1) return true; j += d1 > 0 ? 1 : -1; if (j < 0 || j >= n[1]) return true; t1 += E / Math.abs(d1); } else { if (t2 > 1) return true; k += d2 > 0 ? 1 : -1; if (k < 0 || k >= n[2]) return true; t2 += E / Math.abs(d2); }
    }
  }
  /** Czy w prostopadloscianie nic nie lezy; liczy sie prostopadloscian kazdego trojkata. */
  pusto(lo, hi) {
    const { P, n, od, L, cienkie, kom } = this, [x0, y0, z0] = lo, [x1, y1, z1] = hi, i0 = kom(x0, 0), i1 = kom(x1, 0), j0 = kom(y0, 1), j1 = kom(y1, 1), k0 = kom(z0, 2), k1 = kom(z1, 2);
    for (let k = k0; k <= k1; k++) for (let j = j0; j <= j1; j++) for (let i = i0; i <= i1; i++) { const q = (k * n[1] + j) * n[0] + i; for (let e = od[q], f = od[q + 1]; e < f; e++) { const t = L[e], v = 6 * t; if (P[v] <= x1 && P[v + 3] >= x0 && P[v + 1] <= y1 && P[v + 4] >= y0 && P[v + 2] <= z1 && P[v + 5] >= z0 && !cienkie[t]) return false; } }
    return true;
  }
}

// ---- Rury i ich proste odcinki ---------------------------------------------------------------------------------

/** Rury z nazwa: te z rysunku, a w bloku RBMK takze rura z walczaka do pompy i za pompa, zrzut pary i jedna z rurek kanalow. */
function nazwane(c) {
  const { M } = c, B = M.find('vessel')?.inner, l = [], glowki = B?.reeds?.filter(q => q.part === 'head').length ?? 0, CZESC = { fall: 'fall', main: 'powrot', dump: 'relief', head: 'kanaly' }; for (const r of c.ribbons) {
    if (r.group !== G.pipes && !r.coat || r.duct || !(r.len > 0.5)) continue; const p = M.pipes.find(q => q.id === r.id && r.id !== undefined), k = p ? null : B?.reeds?.find(q => q.at === r.at && (q.part !== 'head' || q.n === glowki >> 1)), rola = p?.role ?? CZESC[k?.part], t = ROLE[rola]; if (!t) continue;
    l.push({ r, p, rola, R: r.half + (r.coat ? r.coat + 1.4 : 4.4), nazwa: t[0], dokad: drugi(M, p, rola, t[1]), obie: t[1] === '=', waga: t[2], flow: p ? p.flow : rola === 'fall' ? M.around?.flow : null, top: p ? p.top : M.around?.top });
  } return l;
}
/** Drugi wiersz: przez zawory, pompy i rozgalezienia az do urzadzenia, w ktorym ta rura sie konczy albo zaczyna. */
function drugi(M, p, rola, jak) {
  if (jak === '=') return 'woda w obie strony'; if (rola === 'fall') return 'do pompy obiegowej'; if (rola === 'powrot') return 'z pompy obiegowej'; if (rola === 'kanaly') return 'do walczaka'; if (!p) return 'z walczaka'; if (!jak) return ''; const [k, dalej] = jak === '>' ? [1, 0] : [0, 1], mapa = jak === '>' ? DO : SKAD; let q = p;
  for (let n = 0; n < 12 && q; n++) { const id = q.ends[k][0], i = M.items.find(i => i.id === id); if (!i) return ''; if (!['joint', 'valve', 'relief', 'pump'].includes(i.kind)) return i.kind === 'vessel' ? i.inner?.drum && ['feed', 'main', 'relief'].includes(rola) ? jak === '>' ? 'do walczaka' : 'z walczaka' : jak === '>' ? 'do reaktora' : 'z reaktora' : ['bypass', 'exhaust'].includes(rola) && i.kind === 'condenser' ? 'para do skraplacza' : mapa[i.kind] ?? ''; q = M.pipes.find(o => o !== q && o.role === rola && o.ends[dalej][0] === id); } return '';
}
/** Proste odcinki rury na wprost albo w pionie: poczatek, kierunek i dlugosc. */
function proste(way) {
  const l = []; for (let a = 0; a + 1 < way.p.length; a++) { let b = a + 1; const t = vec.unit(vec.sub(way.p[b], way.p[a])); while (b + 1 < way.p.length && vec.dot(vec.unit(vec.sub(way.p[b + 1], way.p[b])), t) > 0.9999) b++; const L = vec.len(vec.sub(way.p[b], way.p[a])); if (L > 20 && (Math.abs(t[0]) > 0.999 || Math.abs(t[1]) > 0.999)) l.push({ a: way.p[a], t, L, pion: Math.abs(t[1]) > 0.9 }); a = b - 1; } return l;
}

// ---- Tabliczki -------------------------------------------------------------------------------------------------

/** Napis zlamany na `n` wierszy, tak zeby najdluzszy byl jak najkrotszy. */
function zlam(s, n) { const l = s.split(' '); if (n < 2 || l.length < 2) return [s]; let best = null; for (let k = 1; k < l.length; k++) { const q = [l.slice(0, k).join(' '), ...zlam(l.slice(k).join(' '), n - 1)], m = Math.max(...q.map(e => e.length)); if (!best || m < best.m) best = { m, q }; } return best.q; }
const PISMO = 6.2, MALE = 4.3, STRZALA = 11;
/** Miary tabliczki, na ktorej zmieszcza sie oba jezyki (angielski moze byc troche mniejszy): `wiersze` to liczba wierszy nazwy. */
function miary(q, wiersze, dokad) { const naj = ([pl, en]) => Math.max(pl, 0.84 * en), n = naj([q.nazwa, poAngielsku(q.nazwa)].map(s => Math.max(...zlam(s, wiersze).map(e => e.length)))), m = naj([dokad.length, poAngielsku(dokad).length]); return { wiersze, w: Math.max(30, Math.max(n * 0.5 * PISMO, m * 0.49 * MALE) + 6 + STRZALA), h: 2.6 + wiersze * (PISMO + 0.7) + (dokad ? MALE + 1.4 : 0) + 1.6 }; }

/** Rysuje tabliczke na obrazku: `x, y, w, h` w pikselach, `S` pikseli na jednostke. Strzalka stoi po tej stronie, w ktora plynie. */
export function rysujTabliczke(g, t, x, y, w, h, S) {
  const linie = zlam(tr(t.tekst), t.wiersze), dok = t.dokad ? tr(t.dokad) : '', A = STRZALA * S, lewo = t.strzalka !== 'prawo', X = lewo ? x + A : x, W = w - A, pismo = (s, px, waga) => { g.font = `${waga} ${px}px Barlow, system-ui, sans-serif`; const m = g.measureText(s).width, max = W - 3.4 * S; if (m > max) g.font = `${waga} ${px * max / m}px Barlow, system-ui, sans-serif`; };
  g.fillStyle = '#f4f0e2'; g.fillRect(x, y, w, h); g.fillStyle = '#17324c'; g.fillRect(lewo ? x : x + W, y, A, h); g.strokeStyle = '#17324c'; g.lineWidth = 0.7 * S; g.strokeRect(x + 0.35 * S, y + 0.35 * S, w - 0.7 * S, h - 0.7 * S);
  g.save(); g.translate((lewo ? x : x + W) + A / 2, y + h / 2); g.rotate({ prawo: 0, lewo: Math.PI, gora: -Math.PI / 2, dol: Math.PI / 2, obie: Math.PI / 2 }[t.strzalka]); g.fillStyle = '#ffffff'; const d = Math.min(4.2, t.h * 0.3) * S, e = 3 * S; g.beginPath(); if (t.strzalka === 'obie') { for (const k of [1, -1]) { g.moveTo(k * d, 0); g.lineTo(k * d * 0.25, -e * 0.85); g.lineTo(k * d * 0.25, e * 0.85); g.closePath(); } g.rect(-d * 0.3, -e * 0.3, d * 0.6, e * 0.6); } else { g.moveTo(d, 0); g.lineTo(0, -e); g.lineTo(0, -e * 0.38); g.lineTo(-d, -e * 0.38); g.lineTo(-d, e * 0.38); g.lineTo(0, e * 0.38); g.lineTo(0, e); g.closePath(); } g.fill(); g.restore();
  g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillStyle = '#17222e'; const k = S * t.h / t.miara; let Y = y + 2.1 * k + PISMO * k / 2; for (const s of linie) { pismo(s, PISMO * k, 700); g.fillText(s, X + W / 2, Y); Y += (PISMO + 0.7) * k; } if (dok) { pismo(dok, MALE * k, 500); g.fillStyle = '#3a4a59'; g.fillText(dok, X + W / 2, Y - (PISMO - MALE) * k / 2 + 0.7 * k); }
}

/** Plyta przed rura na dwoch opaskach; `f` = 1 patrzy na gracza przed rura, -1 na kogos za nia. `o.dx`, `o.dy`, `o.dz`: o ile srodek plyty jest odsuniety od osi rury i od jej wierzchu, zeby ominac slup. */
function przypnij(b, q, o, w, h) {
  const { s } = b, { R } = q, { x, y, z, f, pion, dz } = o, a = z + f * (R + 2.2 + dz), e = z + f * (R + ODSTEP + dz); s.with({ keep: true }, () => { s.box([x - w / 2 - 0.9, y - h / 2 - 0.9, Math.min(a, e)], [x + w / 2 + 0.9, y + h / 2 + 0.9, Math.max(a, e)], PLYTA); wsporniki(s, R, o, pion ? 0.3 * h : 0.32 * w, a); });
}
/** Dwie opaski na rurze w odleglosci `u` od srodka plyty, a gdy plyta stoi z boku albo dalej od rury, od kazdej idzie do niej ramie. */
function wsporniki(s, R, { x, y, z, f, pion, dx, dy }, u, tyl) {
  for (const e of [-u, u]) { const p = pion ? [x - dx, y + e, z] : [x + e, y - dy, z], t = pion ? [0, 1, 0] : [1, 0, 0]; s.cyl(vec.add(p, t, -1.3), vec.add(p, t, 1.3), R + 1.8, OPASKA, { n: 12 }); if (Math.abs(tyl - z) > R + 6) s.bar([p[0], p[1], z + f * R * 0.8], [p[0], p[1], tyl], 2.2, BELKA); if (Math.abs(dx) + Math.abs(dy) > 2) s.bar([p[0], p[1], tyl - f * 0.8], [p[0] + dx, p[1] + dy, tyl - f * 0.8], 2.2, BELKA); }
}
/** Przeplywomierz wstawiony w rure: korpus z kolnierzami, tarcza ze wskazowka i szkielko z wirnikiem, ktory kreci sie tak, jak plynie woda. */
function zegar(b, c, q, o) {
  const { s } = b, { R } = q, { x, y, z, f, pion, dx, dy, w, h, r: wielk, wisi } = o, [[tx, ty, tr_], [kx, ky, kr]] = [ZEGAR.tarcza, ZEGAR.szklo].map(l => l.map(v => v * POW * wielk)), przod = z + f * (R + ODSTEP), zp = przod + f * 0.9, uk = (u, v, d = 0) => [x + f * u, y + v, zp + f * d], od = (a, e) => [Math.min(a, e), Math.max(a, e)], [za, zb] = od(wisi ? przod - f * 5 : z + f * (R - 5), przod);
  s.with({ keep: true }, () => {
    s.box([x - w / 2 - 1.2, y - h / 2 - 1.2, za], [x + w / 2 + 1.2, y + h / 2 + 1.2, zb], PLYTA); const t = pion ? [0, 1, 0] : [1, 0, 0];
    if (o.ziemia !== undefined) { const [g, kr] = rurka(q, o), p = o.krociec; for (const u of [-0.32 * w, 0.32 * w]) { s.box([x + u - 1.1, o.ziemia, za + 0.2], [x + u + 1.1, y - h / 2, za + 2.4], BELKA); s.box([x + u - 3, o.ziemia, za - 3], [x + u + 3, o.ziemia + 1.2, za + 6], PLYTA); } s.bar(g[0], g[1], 1.8, OPASKA); s.bar(g[1], kr, 1.8, OPASKA); s.cyl(vec.add(p, t, -2), vec.add(p, t, 2), R + 1.8, OPASKA, { n: 12 }); }
    else if (wisi) wsporniki(s, R, o, 0.3 * (pion ? h : w), przod - f * 1.2);
    else for (const e of [-1, 1]) { const u = e * ((pion ? h : w) / 2 + 3.4), p = [x - dx + t[0] * u, y - dy + t[1] * u, z]; for (const v of [0, 3.2]) s.cyl(vec.add(p, t, e * v - 1.1), vec.add(p, t, e * v + 1.1), R + 4.2, OPASKA, { n: 12 }); }
    for (const [u, v, r] of [[tx, ty, tr_], [kx, ky, kr]]) s.revolve(ring(r, r + 1.3, 0, 1.5), OPRAWA, { o: [x + f * u, y + v, f > 0 ? zp - 0.6 : zp - 0.9], axis: 'z', n: 12 });
  });
  // Miejsca w stanie licza sie na procesorze: wskazowka dochodzi do przeplywu plynnie, a wirnik bierze droge, ktora przebyla woda.
  const max = o.max, K = TAU * 160 / 22800, igla = c.drive((S, dt, was) => { const v = (ZEGAR.od - ZEGAR.kat * clamp(S[q.flow] / max, -0.06, 1.04)) * Math.PI / 180; return dt > 0 && was ? was + (v - was) * (1 - Math.exp(-5 * dt)) : v; }), obrot = c.drive(S => -((S[q.r.phase] * K) % TAU)), plat = (nr, u, v, d, pkt, farba) => { const n = s.n, m = [0, 0, f]; s.one(() => { const i = pkt.map(([a, e]) => s.vertex(uk(u + a, v + e, d), m, a, e, farba)); for (let k = 1; k + 1 < i.length; k++) s.face(i[0], i[k], i[k + 1]); }); pkt.forEach(([a, e], k) => b.zywe.push([n + k, n + k + 1, [-4, nr + (f < 0 ? 0.25 : 0), a, e]])); };
  s.with({ keep: true }, () => {
    plat(igla, tx, ty, 0.5, [[-3, -0.9], [tr_ - 3.4, -0.35], [tr_ - 1.6, 0], [tr_ - 3.4, 0.35], [-3, 0.9]], WSKAZ); for (let k = 0; k < 6; k++) { const a = k * TAU / 6, e = a + 0.62; plat(obrot, kx, ky, 0.3, [[1.2 * Math.cos(a), 1.2 * Math.sin(a)], [(kr - 0.9) * Math.cos(a), (kr - 0.9) * Math.sin(a)], [(kr - 0.9) * Math.cos(e), (kr - 0.9) * Math.sin(e)]], LOPATKA[k % 2]); }
    for (const [u, v, r] of [[tx, ty, 1.7], [kx, ky, 1.6]]) s.cyl(uk(u, v, 0.2), uk(u, v, 1.1), r, PIASTA, { n: 6 });
  });
  b.pulpity.push({ zegar: true, flow: q.flow, max, nazwa: q.nazwa, dokad: q.dokad, strzalka: strzala(q, o.t, f), x, y, z: zp, w, h, yaw: f < 0 ? Math.PI : 0 });
}
/** Rurka od zegara na stojaku: pionowo do wysokosci krocca i prosto do rury. Oddaje dwa punkty pionu i koniec przy rurze. */
function rurka(q, { x, y, zp, h, krociec: p, pion }) { const g = [x, y + h / 2 + 1.4, zp - 3], k = [x, p[1], zp - 3], d = vec.unit(pion ? [k[0] - p[0], 0, k[2] - p[2]] : [0, 0, 1]); if (!pion) k[0] = p[0]; return [[pion ? g : [p[0], g[1], g[2]], k], vec.add(p, d, q.R + 2.2)]; }
/** W ktora strone pokazuje strzalka na plycie: tak, jak plynie woda, dla kogos, kto na nia patrzy. */
const strzala = (q, t, f) => q.obie ? 'obie' : Math.abs(t[1]) > 0.9 ? t[1] > 0 ? 'gora' : 'dol' : t[0] * f > 0 ? 'prawo' : 'lewo';
/** Najmniejsza okragla liczba, przy ktorej pelny przeplyw miesci sie na skali. */
export const skala = v => { const p = 10 ** Math.floor(Math.log10(v)); return [1, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10].map(k => k * p).find(k => k >= 1.08 * v) ?? 10 * p; };

// ---- Gdzie co stoi ---------------------------------------------------------------------------------------------

/** Praca po kawalku: po kazdym `yield` ten, kto ja prowadzi (`pomosty` albo `gotujPomosty`), moze oddac watek przegladarce. */
export function* opisy(b, c) {
  const rury = nazwane(c); if (!rury.length) return; const pomin = new Set(['nastawnia']), X = rury.flatMap(q => q.r.way.p.map(p => p[0])), domy = c.houses.filter(h => !h.low);
  const stoi = b.miejsca.filter(m => !m.skala && !pomin.has(m.k)).map(m => ({ e: [m.x, m.y + OKO, m.z], yaw: m.yaw, pitch: m.pitch, waga: 1, dal: 470, k: m.k, y: m.y }));
  // Pomosty i stropy: gracz moze stanac wszedzie i popatrzec, gdzie chce, ale liczy sie to slabiej niz miejsce z listy.
  const plaskie = b.podlogi.filter(p => !p.dy && !p.gdy && !p.skala && p.x1 - p.x0 > 30 && p.z1 - p.z0 > 24); for (const p of plaskie) { const n = Math.max(1, Math.round((p.x1 - p.x0) / 110)); for (let k = 0; k < n; k++) for (const z of p.z0 < -60 ? [-90, 95] : [Math.min((p.z0 + p.z1) / 2, p.z0 + 30)]) { const x = p.x0 + (p.x1 - p.x0) * (k + 0.5) / n; if (p.kolo && Math.hypot(x - p.kolo.x, z) > p.kolo.r - 8 || p.poza && Math.hypot(x - p.poza.x, z) < p.poza.r + 8 || !domy.some(h => x > h.x0 + c.T + 8 && x < h.x1 - c.T - 8 && Math.abs(z) < h.D - c.T - 8) || stoi.some(q => q.waga < 1 && Math.abs(q.y - p.y) < 5 && Math.hypot(q.e[0] - x, q.e[2] - z) < 60)) continue; stoi.push({ e: [x, p.y + OKO, z], waga: 0.12, dal: 190, y: p.y }); } }
  const Z = Math.max(...stoi.map(q => Math.abs(q.e[2]))) + 20, W = new Zaslony([c.s, b.s], [Math.min(...X, ...stoi.map(q => q.e[0])) - 40, -30, -Z, Math.max(...X, ...stoi.map(q => q.e[0])) + 40, Math.max(...stoi.map(q => q.e[1]), ...rury.flatMap(q => q.r.way.p.map(p => p[1]))) + 60, Z]);
  yield;
  // Kadr ekranu i telefonu; u gory, u dolu i w lewym rogu zostaje miejsce na przyciski, podpowiedzi i plan, a gdy nie `luz`, takze na nizszy zegar gry w telefonie. `m.os` to osie kamery: w prawo, w gore i przed siebie.
  for (const m of stoi) if (m.yaw !== undefined) { const [a, d, u, v] = [Math.cos(m.yaw), Math.sin(m.yaw), Math.cos(m.pitch), Math.sin(m.pitch)]; m.os = [[a, 0, -d], [d * v, u, a * v], [-d * u, v, -a * u]]; }
  /** Jak daleko jest punkt od oczu tego, kto stoi w `m`, albo zero, gdy nie ma go w kadrze. */
  let luz = true; const kadr = (m, p) => { const d = vec.sub(p, m.e), L = vec.len(d); if (L > m.dal || L < 12) return 0; if (!m.os) return Math.abs(d[1]) < 0.8 * L ? L : 0; const w = vec.dot(d, m.os[2]), y = vec.dot(d, m.os[1]) / w, x = vec.dot(d, m.os[0]) / w; return w > 1 && Math.abs(x) < 1.02 && y < (luz ? 0.43 : 0.37) && y > -0.5 && (luz || !(Math.abs(x) < 0.32 && y > 0.23)) && !(x < -0.6 && y > 0.26) ? L : 0; };
  const klucze = [...new Set(rury.map(q => q.rola))]; for (const q of rury) { q.proste = proste(q.r.way); q.k = klucze.indexOf(q.rola); }
  // Rozgalezienie dzieli rure na rysunku na dwie, ale to dalej jedna prosta.
  for (const q of rury) for (const e of q.proste) for (const o of rury) if (o !== q && o.rola === q.rola) { const n = o.proste.findIndex(d => vec.dot(d.t, e.t) > 0.999 && vec.len(vec.sub(d.a, vec.add(e.a, e.t, e.L))) < 2); if (n >= 0) { e.L += o.proste[n].L; o.proste.splice(n, 1); } }
  // Ktore rury widac z ktorego miejsca: tylko tam trzeba je podpisac.
  const pary = new Map(); stoi.forEach((m, n) => { const ile = new Map(); for (const q of rury) for (const { a, t, L } of q.proste) for (let s = 5; s < L; s += 10) { const o = vec.add(a, t, s); if (!kadr(m, o)) continue; const d = vec.sub(m.e, o), pop = vec.unit(vec.sub(d, vec.add([0, 0, 0], t, vec.dot(d, t)))); if (W.wolne(m.e, vec.add(o, pop, q.R + 1.5))) ile.set(q.k, (ile.get(q.k) ?? 0) + 1); } for (const [k, l] of ile) if (l > 2) pary.set(n * 64 + k, m.waga); });
  luz = false;
  // Istniejace tablice, ktorych nic nie moze zaslonic.
  const tablice = [...b.pulpity, ...b.tablice].filter(t => !t.skala), chronione = []; for (const m of stoi) if (m.waga === 1) for (const t of tablice) for (const [u, v] of [[0, 0], [-0.45, 0], [0.45, 0], [0, 0.4], [0, -0.4]]) { const y = t.yaw ?? 0, p = [t.x + Math.cos(y) * u * t.w, t.y + v * t.h, t.z - Math.sin(y) * u * t.w]; if (kadr(m, p) && W.wolne(m.e, vec.add(p, vec.unit(vec.sub(m.e, p)), 2))) chronione.push([m.e, p]); }
  const zajete = [], zaslania = (o, w, h) => chronione.some(([e, p]) => { const s = (o.zp - e[2]) / (p[2] - e[2]); return s > 0 && s < 0.98 && Math.abs(e[0] + (p[0] - e[0]) * s - o.x) < w / 2 + 1 && Math.abs(e[1] + (p[1] - e[1]) * s - o.y) < h / 2 + 1; });
  const wolne = (o, w, h) => !zajete.some(q => Math.abs(q.x - o.x) < (q.w + w) / 2 + 4 && Math.abs(q.y - o.y) < (q.h + h) / 2 + 4 && Math.abs(q.zp - o.zp) < 60) && W.pusto([o.x - w / 2 - 1.5, o.y - h / 2 - 1.5, Math.min(o.zp - o.f * 0.7, o.zp + o.f * 3)], [o.x + w / 2 + 1.5, o.y + h / 2 + 1.5, Math.max(o.zp - o.f * 0.7, o.zp + o.f * 3)]) && !zaslania(o, w, h);
  /**
   * Z ktorych miejsc da sie przeczytac plyte o pismie `px`: [numer, jak wyraznie]. `pkt` to punkty nazwy, ktore musza byc widoczne wszystkie, i punkty reszty, ktore tylko
   * poprawiaja wynik; dla miejsca z listy licza sie tez prety barierek i kadr, bo tam wiadomo, gdzie gracz stoi i gdzie patrzy.
   */
  const czytaja = (o, [nazwa, reszta], px, widza) => { const l = []; for (const n of widza) { const m = stoi[n], L = kadr(m, [o.x, o.y, o.zp]), cos = L && o.f * (m.e[2] - o.zp) / L; if (!L || cos < 0.34) continue; const jak = px * Math.min(1, cos * 1.25) / L, widac = ([u, v]) => { const p = [o.x + o.f * u, o.y + v, o.zp + o.f * 0.6]; return (!m.os || kadr(m, p)) && W.wolne(m.e, p, !!m.os); }; if (jak < 0.0115 || !(m.os ? nazwa : nazwa.filter((_, k) => k % 4 === 2)).every(widac)) continue; l.push([n, Math.min(1, jak / 0.03) * (m.os ? 0.25 + 0.75 * reszta.filter(widac).length / reszta.length : 0.8)]); } return l; };
  const siatka = (us, vs) => vs.flatMap(v => us.map(u => [u, v])), pktZegara = (w, h) => [[...siatka([-0.38 * w, 0, 0.38 * w], [0.41 * h]), [-0.22 * w, 0], [0.27 * w, 0]], siatka([-0.42 * w, -0.1 * w, 0.4 * w], [-0.4 * h])];
  const pktTabliczki = ({ M, r, s }) => { const c = (s === 'prawo' ? -1 : 1) * STRZALA / 2, a = (M.w * r - STRZALA) / 2 - 2, g = M.h * r / 2, d = g - (2.6 + M.wiersze * (PISMO + 0.7)) * r; return [siatka([c - a, c - a / 2, c, c + a / 2, c + a], [g - 2.6 * r, d + 1.6 * r]), siatka([c - a, c, c + a], [2.6 * r - g])]; };
  const widza = klucze.map((_, k) => [...pary.keys()].filter(q => q % 64 === k).map(q => q >> 6)), pokryte = new Map(), zapisz = (q, l) => { for (const [n, j] of l) { const k = n * 64 + q.k; pokryte.set(k, Math.max(pokryte.get(k) ?? 0, j)); } };
  const wzdluz = (q, dl, krok, f) => { for (const e of q.proste) { const m = (e.L - dl(e)) / 2; if (m < 0) continue; const n = Math.max(0, Math.floor(m / krok)); for (let k = -n; k <= n; k++) f(e, vec.add(e.a, e.t, e.L / 2 + k * krok)); } };
  const mur = (o, q, w, h) => { if (plaskie.some(p => o.x > p.x0 && o.x < p.x1 && p.z0 < 40 && p.z1 > -40 && o.y - h / 2 < p.y + 36 && o.y + h / 2 > p.y + 4)) b.mur(o.x - w / 2, o.x + w / 2, o.y - h / 2, o.y + h / 2, ...[o.z, o.zp].sort((p, e) => p - e), { b: 1 }); };

  yield;
  const tyly = stoi.some(m => m.e[2] < -30);
  /** Ile innej rury zaslonilaby plyta: na tym kawalku nie byloby gdzie jej podpisac. */
  const cudze = (q, o, w, h) => rury.reduce((n, d) => d.rola === q.rola ? n : n + d.proste.reduce((n, { a, t, L }) => { const [i, j, W2, H2] = Math.abs(t[1]) > 0.9 ? [0, 1, w, h] : [1, 0, h, w], c = [o.x, o.y], e = a[j] + t[j] * L; return Math.abs(a[i] - c[i]) > W2 / 2 + 4 ? n : n + Math.max(0, Math.min(Math.max(a[j], e), c[j] + H2 / 2) - Math.max(Math.min(a[j], e), c[j] - H2 / 2)); }, 0), 0);
  /** Gdy na samej rurze nikt by zegara nie odczytal, staje obok na stojaku, a z rura laczy go cienka rurka, jak w prawdziwej hali. */
  const stojak = k0 => {
    let best = null; for (const q of rury) { if (q.k !== k0 || q.flow == null || !(q.top > 0)) continue; for (const e of q.proste) for (let d = 4; d < e.L; d += 8) { const p = vec.add(e.a, e.t, d); for (const r of [1, 0.8]) for (const bok of [0, 25, -25, 40, -40]) for (let zp = q.R + 14; zp < q.R + 60; zp += 9) {
      const w = ZEGAR.w * r, h = ZEGAR.h * r, x = p[0] + bok, pod = Math.max(...plaskie.filter(o => x - w / 2 > o.x0 && x + w / 2 < o.x1 && zp > o.z0 + 4 && zp < o.z1 - 4 && o.y < p[1]).map(o => o.y)); if (!(pod > -1e9)) continue; const y = pod + OKO + 2; if (p[1] < y + h / 2 + 4 || p[1] > y + 90) continue;
      const o = { x, y, z: zp - q.R - ODSTEP - 0.9, zp, f: 1, pion: e.pion, dx: 0, dy: 0, t: e.t, r, wisi: false, w, h, ziemia: pod, krociec: p }, l = czytaja(o, pktZegara(w, h), NAPIS * r, widza[k0]); if (!l.length || !W.pusto([x - w / 2 - 4, pod + 2, zp - 5], [x + w / 2 + 4, y + h / 2 + 4, zp + 26]) || !wolne(o, w + 3, h + 3)) continue; const [g, kr] = rurka(q, o); if (!W.wolne(g[0], g[1]) || !W.wolne(g[1], kr)) continue;
      const s = l.reduce((s, [n, j]) => s + stoi[n].waga * (0.4 + j), 0) * r * (1 - Math.abs(bok) / 160 - zp / 400); if (!best || s > best.s) best = { s, q, o, l };
    } } } return best;
  };
  // Najpierw przeplywomierze: jeden na kazdy glowny obieg, na wysokosci oczu kogos, kto stoi naprzeciwko.
  for (const k0 of klucze.map((r, k) => [ROLE[r][2], k]).filter(q => q[0]).sort((p, q) => p[0] - q[0]).map(q => q[1])) {
    let best = null; for (const q of rury) { if (q.k !== k0 || q.flow == null || !(q.top > 0)) continue; for (const r of [1.25, 1, 0.8, 0.65]) for (const wisi of [false, true]) { const w = ZEGAR.w * r, h = ZEGAR.h * r; wzdluz(q, e => wisi ? 0.62 * (e.pion ? h : w) + 4 : (e.pion ? h : w) + 12, 9, (e, p) => { for (const f of tyly ? [1, -1] : [1]) for (const k of wisi ? [1, -1] : [0, 0.4, -0.4, 0.8, -0.8]) { const u = k * (wisi ? q.R + (e.pion ? w : h) / 2 + 3 : q.R);
      const [dx, dy] = e.pion ? [u, 0] : [0, u], o = { x: p[0] + dx, y: p[1] + dy, z: p[2], zp: p[2] + f * (q.R + ODSTEP + 0.9), f, pion: e.pion, dx, dy, t: e.t, r, wisi, w, h }; if (!wolne(o, w + 3, h + 3)) continue; const l = czytaja(o, pktZegara(w, h), NAPIS * r, widza[k0]); let s = 0, oczy = 0; for (const [n, j] of l) { const m = stoi[n], v = clamp(1 - Math.max(0, Math.abs(m.e[1] - o.y) - 12) / 46, 0, 1), d = vec.len(vec.sub(m.e, [o.x, o.y, o.zp])); oczy = Math.max(oczy, d < 200 ? m.os ? Math.max(v, 0.3) : v : 0); s += m.waga * (0.4 + j) * (0.4 + v); } if (!oczy) continue; s = (s + 0.4) * (0.35 + oczy) * (wisi ? 0.7 : 1 - 0.45 * Math.abs(k)) * (r > 1 ? 0.92 : 0.3 + 0.7 * r) * (1 - Math.min(0.5, cudze(q, o, w, h) / 60)); if (!best || s > best.s) best = { s, q, o, l };
    } }); } } best ??= stojak(k0); if (!best) continue;
    const { q, o, l } = best, { w, h } = o; o.max = skala(q.top); zegar(b, c, q, o); zajete.push({ ...o, w: w + (o.pion ? 3 : 14), h: h + (o.pion ? 14 : 3), rola: q.rola }); zapisz(q, l); if (o.ziemia === undefined) mur(o, q, w, h); else b.mur(o.x - w / 2, o.x + w / 2, o.ziemia, o.y + h / 2, o.zp - 4, o.zp + 2, { b: 1 });
  }
  yield;
  // Potem tabliczki: kazda nastepna staje tam, gdzie podpisze najwiecej miejsc, z ktorych rura jest jeszcze bez podpisu.
  const kand = [], ustaw = (q, dz) => { for (const wiersze of [1, 2, 3]) { if (wiersze > q.nazwa.split(' ').length) continue; for (const dokad of q.dokad ? [q.dokad, ''] : ['']) { const M = miary(q, wiersze, dokad); for (const r of dokad || !q.dokad ? [1.35, 1, 0.8, 0.65] : [1.35, 0.8]) { const w = M.w * r, h = M.h * r; wzdluz(q, e => e.pion ? 0.62 * h + 4 : 0.66 * w + 4, 9, (e, p) => {
    if (e.pion ? wiersze === 1 : wiersze === 3) return; const bok = e.pion ? w / 2 + 0.3 * q.R : h / 2 + 0.4 * q.R, m = Math.round(bok / 8), boki = [0]; for (let k = 1; k <= m; k++) boki.push(k / m, -k / m);
    for (const f of tyly ? [1, -1] : [1]) for (const u of boki) { const [dx, dy] = e.pion ? [u * bok, 0] : [0, u * bok]; kand.push({ q, w, h, r, bok: Math.abs(u), wiersze, dokad, px: PISMO * r, miara: M.h, s: strzala(q, e.t, f), M, o: { x: p[0] + dx, y: p[1] + dy, z: p[2], zp: p[2] + f * (q.R + ODSTEP + 0.3 + dz), f, pion: e.pion, dx, dy, dz } }); }
  }); } } } };
  const lista = widza.map(l => l.filter(n => stoi[n].waga === 1)), ile = new Map(); for (const q of rury) ustaw(q, 0); for (let n = 0; n < kand.length; n++) { const k = kand[n]; k.l = wolne(k.o, k.w, k.h) ? czytaja(k.o, pktTabliczki(k), k.px, widza[k.q.k]) : []; if (n % 9000 === 8999) yield; }
  const postaw = k => { const { q, o, w, h } = k; przypnij(b, q, o, w, h); b.tablice.push({ tekst: q.nazwa, dokad: k.dokad, wiersze: k.wiersze, strzalka: k.s, miara: k.miara, x: o.x, y: o.y, z: o.zp, w, h, yaw: o.f < 0 ? Math.PI : 0, styl: 'rura' }); zajete.push({ ...o, w, h, rola: q.rola }); zapisz(q, k.l ?? []); mur(o, q, w, h); ile.set(q.k, (ile.get(q.k) ?? 0) + 1); };
  const wybieraj = () => { for (let n = 0; n < 60; n++) {
    let best = null; for (const k of kand) {
      // Druga tabliczka tej samej rury tuz obok pierwszej ma sens tylko tam, gdzie pierwszej nie da sie przeczytac, i nie z najmniejszym pismem.
      if (!k.l.length) continue; const blisko = zajete.some(o => o.rola === k.q.rola && Math.hypot(o.x - k.o.x, o.y - k.o.y) < 140); if (blisko && (k.r < 0.8 || !k.dokad)) continue; let s = 0, z = 0; for (const [m, j] of k.l) { const nr = m * 64 + k.q.k, waga = pary.get(nr); if (!waga) continue; const byl = pokryte.get(nr) ?? 0; if (byl < (blisko ? 0.12 : 0.4)) { s += waga * (0.5 + j); if (!blisko || waga === 1) z += waga; } else s += 0.1 * waga * Math.max(0, j - byl); }
      if (z < (blisko ? 0.9 : ile.get(k.q.k) ? 0.35 : 0.1)) continue; s *= (k.r > 1 ? 0.9 : k.r > 0.9 ? 1 : 0.8 * k.r + 0.1) * (1 - 0.25 * k.bok) * (k.dokad || !k.q.dokad ? 1 : 0.35); if (!best || s > best.s) best = { s, k }; } if (!best) break;
    const { k } = best; if (wolne(k.o, k.w, k.h)) postaw(k); k.l = [];
  } };
  wybieraj();
  // Glowna rura, ktorej podpisu z ktoregos miejsca z listy dalej nie widac: tabliczka na dluzszych ramionach, przed tym, co ja zaslania.
  for (const odstepy of [[14, 28], [0, 14, 28]]) {
    kand.length = 0; for (const q of rury) { const bez = q.waga ? lista[q.k].filter(n => !(pokryte.get(n * 64 + q.k) >= 0.12)) : []; if (!bez.length) continue; const od = kand.length; for (const dz of odstepy) ustaw(q, dz); for (const k of kand.slice(od)) k.l = wolne(k.o, k.w, k.h) ? czytaja(k.o, pktTabliczki(k), k.px, bez) : []; }
    wybieraj(); luz = true;
  }
  // Rura, ktorej nikt nie przeczyta z miejsca ani z pomostu, tez ma swoja nazwe: przodem tam, skad widac ja z najwiekszej liczby stanowisk, chocby pismo bylo stamtad za male.
  for (const q of rury) { if (q.rola === 'kanaly' || zajete.some(o => o.rola === q.rola)) continue; kand.length = 0; for (const d of rury) if (d.k === q.k) for (const dz of [0, 14, 28]) ustaw(d, dz); let best = null; for (const k of kand) { const { x, y, zp, f } = k.o; if (k.r > 1 || !k.dokad && q.dokad || !wolne(k.o, k.w, k.h)) continue; let s = 0.1; for (const u of [-90, 0, 90]) for (const v of [-80, 0]) if (W.wolne([x + u, y + v, zp + f * 150], [x, y, zp + f * 0.6])) s += 0.1; for (const m of stoi) if ((m.e[2] - zp) * f > 20 && W.wolne(m.e, [x, y, zp + f * 0.6])) s += m.waga; s *= k.r * (1 - 0.4 * k.bok) * (k.o.dz ? 0.6 : 1); if (!best || s > best.s) best = { s, k }; } if (best) postaw(best.k); }
}
