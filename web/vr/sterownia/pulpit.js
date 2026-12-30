// Wspolne czesci pulpitow: SCRAM, moc zadana, kasowanie alarmow i stanowisko instruktora z awariami i tempem czasu.
import { paint } from './bryla.js';
import { C } from './przyrzady.js';
import { Place, Face } from './bryla.js';
import { nice } from './sygnaly.js';

export const PACES = [0, 1, 10, 60, 600];
const flow = k => n => [0, nice(k * n.steam)], pc = [0, 100];
/** Wielkosci, ktore podaje symulacja: napis, zakres skali, jednostka i ile miejsc po przecinku. */
export const READ = {
  mw: ['Moc cieplna', n => [0, nice(1.15 * n.mw)], 'MW'], load: ['Moc reaktora', [0, 120], '%'], mwe: ['Moc generatora', n => [0, nice(1.15 * n.mwe)], 'MW'], p: ['Ciśnienie', n => [0, nice(1.3 * n.p)], 'bar'], rods: ['Pręty wsunięte', pc, '%'], fuel: ['Paliwo', [0, 3000], '°C'], voids: ['Para w rdzeniu', pc, '%'], level: ['Poziom wody', n => [0, nice(1.35 * (n.level || 10))], 'm', 1], waterT: ['Temperatura wody', [0, 400], '°C'],
  steam: ['Para', flow(1.2), 'kg/s'], feed: ['Woda zasilająca', flow(1.2), 'kg/s'], feedT: ['Temperatura zasilającej', [0, 300], '°C'], ring: ['Obieg wody', n => [0, nice((n.ring ?? 7.3) * n.steam)], 'kg/s'], inject: ['Wtrysk', flow(0.25), 'kg/s'], leak: ['Wyciek', flow(0.5), 'kg/s'], relief: ['Zawór bezpieczeństwa', pc, '%'], stock: ['Zapas wody do wtrysku', pc, '%'], rpm: ['Obroty turbiny', [0, 4000], '/min'], vac: ['Próżnia', pc, 'kPa'], condT: ['Skraplacz', [0, 120], '°C'], cooling: ['Wydajność chłodzenia', [0, 120], '%'], basin: ['Woda chłodząca', [0, 60], '°C'],
  mainOpen: ['Zawór turbiny', pc, '%'], bypassOpen: ['Obejście turbiny', pc, '%'], dieselLeft: ['Zapas oleju diesla', pc, '%'], batteryLeft: ['Akumulatory', pc, '%'], box: ['Ciśnienie w obudowie', [0, 5], 'bar', 1], sgLevel: ['Poziom w wytwornicy', n => [0, nice(1.4 * n.sg)], 'm', 1], sgP: ['Ciśnienie pary', n => [0, nice(1.35 * n.sgP)], 'bar'], prz: ['Poziom w stabilizatorze', pc, '%'], coolFlow: ['Obieg chłodzący', n => [0, nice((n.cool ?? 22) * n.steam)], 'kg/s'], target: ['Moc zadana', pc, '%'], h2: ['Wodór', [0, 200], 'kg'],
  thrust: ['Ciąg silnika', n => [0, nice(0.27 * n.mw)], 'kN'], gas: ['Przepływ wodoru', n => [0, nice(0.033 * n.mw)], 'kg/s'], gasOpen: ['Zawór wodoru', pc, '%'],
};
/** Stos wskaznikow listwowych, jeden pod drugim; `null` to przyrzad bez obwodu w tej symulacji. Litera po dwukropku oznacza drugi tor pomiaru tej samej wielkosci. */
export function stack(H, f, x, top, keys, { k = 1, pitch = 0.0555, text = 0.0052, tint } = {}) { keys.forEach((key, j) => { const y = top - j * pitch * k; if (!key) { H.strip(f, x, y, { sig: null, span: [0, 1], digits: 1, unit: '', title: 'Rezerwa', k, text: text * k, tint: 0x77797c }); return; } const [id, tor] = key.split(':'), [t, span, unit, digits] = READ[id]; H.strip(f, x, y, { sig: id, span, unit, digits, k, text: text * k, tint: tint ?? [C.red, 0x1f4fae][j % 2], title: H.tr(t) + (tor ? `, ${tor}` : '') }); }); }
/** Rejestrator wielkosci z listy. */
export const recorder = (H, f, x, y, w, h, key, tint) => { const [title, span, unit, digits] = READ[key]; H.tape(f, x, y, w, h, { sig: key, span, unit, digits, title, tint }); };
export const dialOf = (H, f, x, y, s, key, more) => { const [title, span, unit] = READ[key]; H.meter(f, x, y, s, { sig: key, span, unit, title, ...more }); };
const AUTO = 'Pokrętło w rezerwie: tym steruje automat';
/** Rzad pokretel bez wlasnego polecenia: gra nie daje recznego sterowania w tym widoku, wiec sa opisane jako rezerwa. `lamps` dodaje nad nimi zgaszone lampki. */
export function spares(H, f, x, y, n, step, { title, lamps = false, type } = {}) { for (let k = 0; k < n; k++) { H.knob(f, x + k * step, y, { type, sig: '0', span: [-1, 1], name: AUTO, passive: true, idle: true }); if (lamps) H.lamp(f, x + k * step, y + 0.034, [C.amber, C.green, 0xdfe3e6][k % 3], '0'); } if (title) H.label(f, title, x + (n - 1) * step / 2, y + (lamps ? 0.053 : 0.031), 0.0062, { room: n * step }); }
/** Ramka wokol grupy przyrzadow. */
export const group = (H, f, x0, y0, x1, y1, title) => { H.ink.frame(f, x0, y0, x1, y1, 0.0011, 0x4b5153); if (title) { const t = H.tr(title), w = H.ink.width(t, 0.0066) + 0.010; H.ink.fill(f, (x0 + x1 - w) / 2, y1 - 0.006, (x0 + x1 + w) / 2, y1 + 0.006, H.plain ?? 0xd6d7cf, { z: 0.00045 }); H.ink.text(f, t, (x0 + x1) / 2, y1, 0.0066, { z: 0.0006 }); } };
/** Para lampek i uchwyt urzadzenia, ktorym steruje automat. */
export function gear(H, f, x, y, sig, name, words = ['pracuje', 'stoi'], type) { H.lamp(f, x - 0.022, y + 0.052, C.green, `${sig}.on`); H.lamp(f, x + 0.022, y + 0.052, C.red, `${sig}.off`); H.knob(f, x, y, { type, sig: `${sig}.on`, span: [-0.4, 1.4] }); H.label(f, name, x, y - 0.036, 0.0064, { room: 0.105 }); H.hit(f, x, y + 0.01, 0.085, 0.12, { d: 0.03, passive: true, name, show: () => `${H.tr(words[H.sig.get(`${sig}.on`) > 0.5 ? 0 : 1])}, ${H.tr('steruje automat')}` }); }
/** Karteczka przyklejona przez obsluge. */
export function sticky(H, f, x, y, w, h, text, { color = 0xe9d874, size = 0.0062, turn = 0 } = {}) { const p = f.place.move(x, y).turn('z', turn), g = new Face(p, w, h); g.light = (u, v) => f.light(x + u, y + v); H.shades.push({ place: p, w: w / 2, h: h / 2, r: 0.001, soft: 0.004 }); H.ink.fill(g, -w / 2, -h / 2, w / 2, h / 2, color, { z: 0.0008 }); H.ink.text(g, H.ink.wrap(H.tr(text), size, w * 0.86, 4), 0, 0, size, { color: 0x27356b, z: 0.0011, room: w * 0.88 }); }
const pct = v => `${Math.round(v)}%`;

/** Potwierdzenie, cisza i proba lampek. */
export function alarmKeys(H, face, x, y, { w = 0.062, h = 0.034, gap = 0.012, column = false } = {}) {
  [['Potwierdź', 0xf0e6c8, 'al.any', 'accept', 'Potwierdź alarmy'], ['Cisza', 0xd8d8d2, '0', 'mute', 'Wycisz brzęczyk'], ['Próba lamp', 0xd8d8d2, '0', 'test', 'Zapal na próbę wszystkie okienka']].forEach(([s, tint, sig, id, name], k) => { const d = (k - 1) * ((column ? h : w) + gap); H.key(face, x + (column ? 0 : d), y - (column ? d : 0), w, h, tint, sig, { id, label: s, name, text: Math.min(0.0125, h * 0.30), act: { id } }); });
}
/** Moc zadana: liczba i klawisze co 5 procent. */
export function powerSet(H, face, x, y, { tint = 0x7dffb0, big = 0.034, title = true } = {}) {
  H.number(face, x, y + big * 1.1, big, 3, { sig: 'target', unit: '%', name: 'Moc zadana', title: title ? 'Moc zadana' : undefined, titleSize: 0.012, tint }); const s = 0.036;
  [[-10, -1.62], [-5, -0.54], [5, 0.54], [10, 1.62]].forEach(([d, k]) => H.key(face, x + k * (s + 0.008), y - s * 0.78, s, s, d < 0 ? 0xcfd6dc : 0xf2e2b0, '0', { id: `moc${d}`, label: d < 0 ? `−${-d}` : `+${d}`, text: 0.0165, name: d < 0 ? 'Zmniejsz moc zadaną' : 'Zwiększ moc zadaną', show: () => pct(H.sig.get('target')), act: { id: 'power', by: d } }));
}
/** Czerwony grzybek SCRAM; z klapka trzeba ja najpierw odchylic. */
export function scramButton(H, face, x, y, { name = 'SCRAM', cover = true, text = 'SCRAM', plate = 0.13 } = {}) {
  const m = H.mold, p = face.place.move(x, y, 0); const lid = m.box(p.move(0, 0, 0.002), plate, plate * 1.4, 0.004, paint(0xe6c21f, { rough: 0.5 }), { r: 0.001, centre: true, skip: 'z', k: 1.4 }); const f = face.over(lid.Z, 0.004); for (let k = 0; k < 9; k++) { const t = -plate / 2 + (k + 0.5) * plate / 9; for (const s of [-1, 1]) H.ink.line(f, x + t - 0.005, y + s * plate * 0.70 - s * 0.010 - 0.005, x + t + 0.005, y + s * plate * 0.70 - s * 0.010 + 0.005, 0.0052, 0x17181a); }
  H.put('mushroom', f, x, y, { tint: C.red, press: 'pr.scram', shade: [0.075, 0.075, 0.037, 0.010] }); H.label(f, text, x, y - plate * 0.46, 0.0215, { room: plate * 0.82 }); H.lamp(f, x + plate * 0.38, y + plate * 0.38, C.red, 'scram');
  if (cover) { const s = 0.086, q = f.place.move(x + s / 2, y + s / 2, 0.004); H.put('flap', face, x, y, { place: new Place(q.o, q.z, q.y.map(v => v), q.x.map(v => -v)).move(0.0, 0, s / 2).turn('y', 0), sig: 'cover' }); }
  return H.hit(f, x, y, 0.09, 0.09, { d: 0.05, ring: [plate, plate * 1.4], name, cover, press: 'pr.scram', show: () => H.tr(H.sig.get('scram') > 0.5 ? 'Pręty w rdzeniu' : cover && H.sig.get('cover') < 0.5 ? 'Najpierw odchyl klapkę' : 'gotowy'), act: { id: 'scram' } });
}
/** Najwieksze pismo, przy ktorym napis miesci sie na klawiszu w najwyzej dwoch wierszach: [napis, wielkosc]. */
const fit = (ink, s, w, h) => { for (let size = 0.0135; ; size -= 0.0005) { const t = ink.wrap(s, size, w, 2), l = t.split('\n'); if (size < 0.006 || Math.max(...l.map(q => ink.width(q, size))) <= w && size * (1 + 1.4 * (l.length - 1)) <= h) return [t, size]; } };
/** Stanowisko instruktora: awarie z listy tej elektrowni, tempo czasu i „Od nowa”. `H.faults` zmienia sala, gdy pozna elektrownie. */
export function instructor(H, face, x, y, w) {
  const n = 4, gap = 0.008, kw = (w - gap * (n - 1)) / n, h = 0.040; H.label(face, 'Stanowisko instruktora: awarie i czas', x + w / 2, y + 0.2245, 0.0125, { room: w });
  for (let k = 0; k < 8; k++) { const cx = x + kw / 2 + (k % n) * (kw + gap), cy = y + 0.180 - Math.floor(k / n) * (h + gap); H.key(face, cx, cy, kw, h, 0xf1d9b0, `f.${k}`, { id: `awaria${k}`, name: () => H.faults[k]?.name ?? '', show: () => { const f = H.faults[k]; return f?.on ? H.tr('trwa') : f?.off ? H.tr('niedostępna') : ''; }, live: () => !!H.faults[k] && !H.faults[k].off, act: { id: 'fault', slot: k } }); H.later.push(ink => { const f = H.faults[k]; const [name, size] = f ? fit(ink, f.name, kw * 0.84, h * 0.70) : ['—', 0.0056]; ink.text(face, name, cx, cy, size, { room: kw * 0.9, z: 0.0096, lead: 1.4 }); }); }
  const pw = (w - gap * 5) / 6; PACES.forEach((v, k) => H.key(face, x + pw / 2 + k * (pw + gap), y + 0.072, pw, 0.034, 0xbfe0c4, `pace.${k}`, { id: `tempo${v}`, label: v ? `${v}×` : 'Pauza', text: 0.0145, name: 'Tempo czasu', show: () => v ? `${v}×` : H.tr('Pauza'), act: { id: 'pace', value: v } }));
  H.key(face, x + w - pw / 2, y + 0.072, pw, 0.034, 0xd8d8d2, 'spent', { id: 'nowa', label: 'Od nowa', text: 0.0125, name: 'Od nowa', act: { id: 'again' } });
}
