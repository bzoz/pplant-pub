// Ktore sale ma jaka elektrownia i jak lacza sie drzwiami. Mapy swiatla zaleza tylko od bryly, wiec kilka typow moze miec te sama.
// Korytarz biegnie za elektrownia, wzdluz osi rysunku: x rosnie w prawo na schemacie, a +z to przod, skad oglada sie rysunek. Hale sa z przodu, w kolejnosci ze schematu, nastawnia z tylu.
/** Drzwi korytarza; `do` to klucz sali albo 'teren'. */
const W = {
  teren: { do: 'teren', koniec: 1, w: 1.7, h: 2.3, napis: 'WYJŚCIE NA TEREN', styl: 'wyjscie' }, maszynownia: { do: 'maszynownia', x: 24, z: 1, w: 1.9, h: 2.4, napis: 'HALA TURBIN' }, sterownia: { do: 'sterownia', x: 18.5, z: -1, w: 1.4, h: 2.1, napis: 'NASTAWNIA' },
  reaktor: { do: 'reaktor', x: 9, z: 1, w: 1.7, h: 2.3, napis: 'HALA REAKTORA', styl: 'radio' }, sluza: { do: 'sluza', x: 13.5, z: 1, w: 1.3, h: 2.15, napis: 'POD KOPUŁĘ', styl: 'radio' }, basen: { do: 'basen', x: 5, z: 1, w: 1.7, h: 2.3, napis: 'BASEN PALIWOWY', styl: 'radio' },
};
const KORYTARZE = { a: ['teren', 'maszynownia', 'sterownia', 'reaktor'], b: ['teren', 'maszynownia', 'sterownia', 'basen', 'sluza'], c: ['teren', 'sterownia', 'reaktor'] };
/** Hala reaktora kazdego typu: plik, funkcja, dane i mapa. */
const HALE = {
  rbmk: ['rbmk', 'halaRbmk', {}, 'rbmk'], bwr: ['bwr', 'halaBwr', {}, 'bwr'], heavy: ['ciezka', 'halaCandu', {}, 'candu'], pebble: ['kule', 'halaKul', {}, 'kule'], pool: ['otwarty', 'halaBasenowa', {}, 'otwarty'], test: ['otwarty', 'halaMala', {}, 'maly'],
};
/** Po ktorej stronie reaktora stoi turbina na rysunku: 1 na prawo, -1 na lewo. */
export const strona = L => { const x = k => { const i = L.items.find(q => q.kind === k); return i && (i.b[0] + i.b[2]) / 2; }, r = x('vessel') ?? x('core'), t = x('turbine'); return r !== undefined && t < r ? -1 : 1; };
/** W tych brylach para wychodzi w strone przeciwna niz na rysunku, wiec stoja odbite. */
const ODWROTNE = new Set(['pebble', 'test']);
/** `turbina`: czy ta elektrownia w ogole ja ma; `strona`: 1, gdy na rysunku stoi na prawo od reaktora, -1, gdy na lewo. Wtedy odbity jest caly uklad (`Pokoj`). */
export function plan(kind, moc, turbina = true, strona = 1) {
  // Okret to przedzial maszynowy i centrala: nie ma korytarza, budynkow ani terenu. Miedzy nimi przechodzi sie przez grodz, ze sciemnieniem.
  if (kind === 'sub') return { reaktor: { plik: 'okret', fn: 'przedzial', o: {}, mapa: 'okret' }, sterownia: { plik: 'zaslepka', fn: 'zaslepka', o: { siatka: { gest: 14 } }, mapa: 'zaslepka', obcy: true, wyjscie: ['reaktor', 'grodz'] } };
  const out = {}, k = kind === 'pwr' ? 'b' : turbina ? 'a' : 'c', N = moc < 260 ? 1 : Math.min(4, Math.max(2, Math.round(moc / 350)));
  out.korytarz = { plik: 'korytarz', fn: 'korytarz', o: { L: 30, wyjscia: KORYTARZE[k].map(d => W[d]), siatka: { gest: 16 } }, mapa: `korytarz-${k}` };
  if (turbina) out.maszynownia = { plik: 'maszynownia', fn: 'maszynownia', o: { N, kind }, mapa: `maszynownia-${N}` };
  out.sterownia = { plik: 'zaslepka', fn: 'zaslepka', o: { siatka: { gest: 14 } }, mapa: 'zaslepka', obcy: true };
  if (kind === 'pwr') { const petle = moc > 1200 ? 4 : 3; out.basen = { plik: 'basen', fn: 'halaPaliwa', o: {}, mapa: 'basen' }; out.sluza = { plik: 'kopula', fn: 'sluza', o: { siatka: { gest: 24, bok: 1024 } }, mapa: 'sluza' }; out.reaktor = { plik: 'kopula', fn: 'kopula', o: { petle, siatka: { gest: 8 } }, mapa: `kopula-${petle}` }; }
  else { const [plik, fn, o, mapa] = HALE[kind] ?? HALE.rbmk; out.reaktor = { plik, fn, o, mapa }; }
  for (const [s, q] of Object.entries(out)) q.odbita = !q.obcy && strona < 0 !== (s === 'reaktor' && ODWROTNE.has(kind));
  return out;
}
/** Wszystkie mapy do wypieczenia: nazwa -> z czego powstaje. */
export function mapy() { const out = {}; for (const [k, p, t = true] of [['rbmk', 1000], ['pwr', 1000], ['pwr', 1600], ['bwr', 1386], ['heavy', 700], ['pebble', 92], ['pool', 0, false], ['test', 1], ['sub', 45]]) for (const q of Object.values(plan(k, p, t))) out[q.mapa] ??= q; return out; }
/** Gdzie gracz staje najpierw: najmocniejszy widok tej elektrowni. */
export const start = p => p.maszynownia ? ['maszynownia', 'wejscie'] : ['reaktor', 'wejscie'];
/** Miejsca do skoku: [sala, miejsce, nazwa, nazwa sali]. Zostaja te, ktore sala naprawde ma. */
const HALA = { pwr: 'Pod kopułą' }, OKRET = [['reaktor', 'wejscie', 'Między turbozespołami', 'Przedział maszynowy'], ['reaktor', 'pulpit', 'Stanowisko sterowania', 'Przedział maszynowy'], ['reaktor', 'grodz', 'Grodź przedziału reaktora', 'Przedział maszynowy'], ['sterownia', 'wejscie', 'Centrala okrętu', 'Centrala okrętu'], ['sterownia', 'reaktor', 'Pulpit reaktora', 'Centrala okrętu'], ['sterownia', 'instruktor', 'Pulpit instruktora', 'Centrala okrętu']], MIEJSCA = kind => { if (kind === 'sub') return OKRET; const r = HALA[kind] ?? 'Hala reaktora'; return [
  ['maszynownia', 'stol', 'Turbina', 'Hala turbin'], ['maszynownia', 'galeria', 'Galeria nad turbiną', 'Hala turbin'], ['maszynownia', 'dol', 'Skraplacz i pompy pod turbiną', 'Hala turbin'], ['maszynownia', 'wejscie', 'Wejście do hali turbin', 'Hala turbin'],
  ['reaktor', 'wejscie', kind === 'pwr' ? 'Wytwornice nad głową' : 'Wejście do hali reaktora', r], ['reaktor', 'plyta', 'Na płycie reaktora', r], ['reaktor', 'pokrywa', 'Przy pokrywie reaktora', r], ['reaktor', 'czolo', 'Przed czołem reaktora', r], ['reaktor', 'most', 'Na moście', r], ['reaktor', 'pompy', 'Pompy główne', r], ['reaktor', 'basen', 'Basen na zużyte paliwo', r], ['reaktor', 'gablota', 'Kula paliwa', r],
  ['basen', 'wejscie', 'Basen na zużyte paliwo', 'Budynek paliwowy'], ['sterownia', 'wejscie', 'Wejście do nastawni', 'Nastawnia'], ['sterownia', 'reaktor', 'Pulpit reaktora', 'Nastawnia'], ['sterownia', 'instruktor', 'Pulpit instruktora', 'Nastawnia'], ['korytarz', 'wejscie', 'Korytarz', 'Korytarz'], ['sluza', 'wejscie', 'Śluza', 'Korytarz'], ['teren', 'drzwi', 'Przed wejściem', 'Na zewnątrz'], ['teren', 'brama', 'Widok na elektrownię', 'Na zewnątrz'], ['teren', 'dach', 'Na dachu', 'Na zewnątrz'],
]; };
/** `ma(sala, miejsce)`: czy wczytana sala ma to miejsce; `undefined`, gdy jeszcze nie wiadomo. */
export const miejsca = (p, kind, ma = () => undefined) => MIEJSCA(kind).filter(([s, m]) => (s === 'teren' || p[s]) && (ma(s, m) ?? (m !== 'plyta' && m !== 'pokrywa' && m !== 'czolo' && m !== 'most' && m !== 'pompy' && m !== 'basen' && m !== 'gablota')));
