// Stan elektrowni dla sterowni: to, co widac na wskaznikach, pochodzi z tablicy stanu, ukladu i kart elementow, tych samych, ktore pokazuje strona.
import { SIGNALS } from './farba.js';

const ZERO = 1e-9, clamp = (v, a, b) => Math.min(b, Math.max(a, v));
/** Najblizsza okragla liczba nie mniejsza od `x`, dobra na koniec skali. */
export const nice = x => { const e = 10 ** Math.floor(Math.log10(Math.max(x, 1e-6))); for (const k of [1, 1.2, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10]) if (k * e >= x * 0.9999) return +(k * e).toPrecision(6); return 10 * e; };
/** Liczba i jednostka z napisu na karcie elementu: po polsku z przecinkiem, po angielsku z kropka. */
const read = t => { const m = /^\s*([-−]?\d+(?:[.,]\d+)?)\s*(\S.*)?$/.exec(t ?? ''); return m ? [parseFloat(m[1].replace(',', '.').replace('−', '-')), (m[2] ?? '').trim()] : null; };

/** Numery liczb podawanych na karte graficzna. `lag` to bezwladnosc wskazowki w sekundach. */
export class Signals {
  constructor(paints) { this.map = paints.sigMap; this.v = paints.sig; this.to = new Float32Array(SIGNALS); this.k = new Float32Array(SIGNALS); this.names = new Map([['0', 0], ['1', 1]]); this.n = 2; this.to[1] = this.v[1] = 1; }
  id(name, lag = 0.25) { let i = this.names.get(name); if (i === undefined) { i = this.n++; if (i >= SIGNALS) throw new Error('za duzo sygnalow'); this.names.set(name, i); this.k[i] = lag; } return i; }
  /** Ciagly kawalek numerow pod wspolna nazwa. */
  row(name, n, lag = 0.25) { const a = this.id(`${name}.0`, lag); for (let k = 1; k < n; k++) this.id(`${name}.${k}`, lag); return a; }
  set(name, v) { const i = this.names.get(name); if (i !== undefined) this.to[i] = Number.isFinite(v) ? v : 0; }
  get(name) { const i = this.names.get(name); return i === undefined ? 0 : this.to[i]; }
  tick(dt, jump) { const { v, to, k } = this; for (let i = 0; i < this.n; i++) v[i] = jump || k[i] <= 0 ? to[i] : v[i] + (to[i] - v[i]) * (1 - Math.exp(-dt / k[i])); this.map.needsUpdate = true; }
}

/** Tyle sekund przyrzady dzialaja po zaniku pradu na wlasnych przetwornicach, gdy nie ma akumulatorow. */
const HOLD = 45;
/** Czyta stan w kazdej postaci, w jakiej krazy po stronie: `Plant` (S, layout, model), `Stage` (plant) albo sama tablica. */
export class Reader {
  constructor() { this.v = { t: 0, load: 0, dead: false, fresh: true }; this.wait = 0; this.cold = 0; this.panel = null; this.rated = 0; this.info = {}; }
  /** Zwraca prawde, gdy przyszla inna elektrownia. */
  take(state, dt) {
    const P = state?.S ? state : state?.plant?.S ? state.plant : null, S = P?.S ?? (state?.length > 72 ? state : state?.state), L = P?.layout ?? state?.layout ?? this.L, m = P?.model ?? state?.model ?? null; if (!S || S.length < 72) return false; this.S = S;
    const other = L !== this.L; if (other) { this.L = L; this._find(L); this.rated = 0; this.info = {}; this.wait = 0; }
    this.model = m; this.pace = state?.pace ?? P?.pace ?? S[70] ?? 1; this._head(S, dt); this.wait -= dt; if (this.wait <= 0) { this.wait = 0.3; this._ask(m, state); } this._parts(S); return other;
  }
  _find(L) {
    const I = L?.items ?? [], one = (k, r) => I.find(i => i.kind === k && (!r || r.includes(i.role))) ?? null; this.items = {
      vessel: one('vessel') ?? one('pool'), core: one('core'), boiler: one('boiler'), pressurizer: one('pressurizer'), turbine: one('turbine'), low: one('low_turbine'), generator: one('generator'), condenser: one('condenser') ?? one('exchanger'), sink: one('tower') ?? one('sea'), tank: one('injection'), diesel: one('diesel'), battery: one('battery'), accumulator: one('accumulator'), filter: one('filter'), containment: one('containment'),
      feed: one('pump', ['feed']), cool: one('pump', ['cold', 'hot']), ring: one('pump', ['cold_leg', 'hot_leg', 'pool_out', 'pool_in']), inject: one('pump', ['injection']), main: one('valve', ['main']), bypass: one('valve', ['bypass']), relief: one('relief'), shot: one('valve', ['injection']), nozzle: one('nozzle'), gas: one('valve', ['suction']) };
    this.pipes = { feed: L?.pipes?.find(p => p.role === 'feed'), main: L?.pipes?.find(p => p.role === 'main') }; this.drum = I.find(i => i.inner?.ids)?.inner.ids ?? null;
  }
  _head(S, dt) {
    const v = this.v, was = v.load; if (S[0] < v.t - 1e-3) v.again = true; else v.again = false; const gone = Math.max(0, S[0] - v.t); v.t = S[0]; v.dtm = v.again ? 0 : gone;
    Object.assign(v, { load: S[1], mw: S[2], mwe: S[3], p: S[4], rpm: 3000 * S[5], rods: 100 * S[7], bare: S[9], melted: S[10], fuel: S[11], basin: S[12], cooling: 100 * S[15], scram: S[16] > 0.5, exploded: S[17] > 0.5, ruptured: S[18] > 0.5, box: S[20], voids: 100 * S[21], leak: S[22], h2: S[36], steam01: S[27], grid: S[28] > 0.5, popped: S[31] > 0.5, fallen: S[33] > 0.5, wrecked: S[34] > 0.5, flood: S[35], hole: S[37] > 0, dark: S[38] > 0.5, lost: S[39] > 0.5, diesel: S[40] > 0.5, eaten: S[46], quake: S[57], relief: 100 * S[59], burned: S[61] > 0.5, hatch: S[62] > 0.5, wet: S[64] > 0.5, stuck: S[66] > 0.5, inject: S[69], bath: 100 * S[30] });
    // Jak szybko rosnie moc, na sekunde modelu, wzgledem niej samej.
    const rate = v.dtm > 0 && was > 0 ? (v.load - was) / Math.max(0.01, was) / v.dtm : 0; v.rate = v.dtm > 0 ? (v.rate ?? 0) + (rate - (v.rate ?? 0)) * Math.min(1, v.dtm / 0.8) : 0;
    if (v.load > 0.02 && v.mw > 0) { const r = v.mw / v.load; if (Math.abs(r / (this.rated || 1e-9) - 1) > 0.02) { this.rated = r; v.fresh = true; } }
    if (this.old && v.dark) this.cold += dt; else this.cold = 0; this.old = v.dark;
  }
  /** Karty elementow i panel: kilka razy na sekunde wystarcza. */
  _ask(m, state) {
    const get = id => { if (id === undefined || id === null || !m?.info) return []; const s = m.info(id), i = typeof s === 'string' ? JSON.parse(s) : s; return (i?.rows ?? []).map(r => read(r[1])).filter(Boolean); }, by = (rows, unit, n = 0) => rows.filter(r => unit.includes(r[1]))[n]?.[0];
    const I = this.items, id = i => i?.id, f = this.info, bar = (rows, n = 0) => { const r = rows.filter(r => r[1] === 'bar' || r[1] === 'kPa')[n]; return r && (r[1] === 'kPa' ? r[0] / 100 : r[0]); };
    try {
      const T = get(id(I.turbine)), V = get(id(I.vessel)), B = get(id(I.boiler)), F = get(this.pipes.feed?.id), C = get(id(I.condenser)), P = get(id(I.feed)), O = get(id(I.sink)), R = this.drum ? get(this.drum[1]) : get(id(I.ring)), Z = get(id(I.pressurizer)), W = get(id(I.cool)), D = get(id(I.tank)), N = get(id(I.nozzle));
      Object.assign(f, { steam: by(T, 'kg/s'), feed: by(F, 'kg/s') ?? by(P, 'kg/s'), feedT: by(F, '°C'), level: by(V, 'm'), waterT: by(V, '°C'), sgLevel: by(B, 'm'), sgP: bar(B), vac: bar(C) === undefined ? undefined : bar(C) * 100, condT: by(C, '°C'), ring: by(R, 'kg/s'), prz: by(Z, '%'), coolFlow: by(W, 'kg/s'), out: by(O, '°C'), stock: by(D, '%'), thrust: by(N, 'kN'), gas: by(N, 'kg/s'), known: !!m?.info });
      const p = typeof state?.control === 'function' ? state.control() : m?.panel ? JSON.parse(m.panel()) : null; if (p && 'drives' in p) this.panel = p;
    } catch (e) { if (!this.told) console.warn('sterownia: karta elementu', e); this.told = true; }
  }
  /** Lampka urzadzenia z tablicy stanu: 0 brak go w projekcie, 1 pracuje albo otwarty, 2 stoi, 3 zepsuty albo zamkniety. */
  lamp(i) { return i ? this.S[i.at + 5] : 0; }
  _parts(S) {
    const I = this.items, v = this.v, f = this.info, busy = i => !!i && S[i.at + 4] > 0.5; Object.assign(v, f); v.feedOn = this.lamp(I.feed) === 1; v.coolOn = this.lamp(I.cool) === 1; v.injectOn = this.lamp(I.inject) === 1; v.ringOn = I.ring ? this.lamp(I.ring) === 1 : (f.ring ?? 0) > 1; v.mainOpen = I.main ? 100 * S[I.main.at + 4] : 0; v.bypassOpen = I.bypass ? 100 * S[I.bypass.at + 4] : 0; v.gasOpen = I.gas ? 100 * S[I.gas.at + 4] : 0; v.dieselLeft = I.diesel ? 100 * S[I.diesel.at + 6] : 0; v.batteryLeft = I.battery ? 100 * S[I.battery.at + 6] : 0; v.batteryOn = busy(I.battery);
    v.has = I; v.dead = v.dark && !v.batteryOn && this.cold > HOLD; if (this.panel) { v.target = 100 * this.panel.target; v.spent = this.panel.spent; } v.steam ??= v.steam01 * this.rated * 0.54;
  }
  /** Srednia moc i temperatura paliwa w prostokacie rdzenia; wspolrzedne od 0 do 1, z dolu. Zniszczone miejsca nic nie pokazuja. */
  zone(x, z, w, h) { const { grid, cells, cell } = this.L, [nx, nz] = grid, S = this.S; let q = 0, t = 0, n = 0; for (let i = Math.floor(x * nx); i < Math.max(Math.floor(x * nx) + 1, Math.round((x + w) * nx)) && i < nx; i++) for (let j = Math.floor(z * nz); j < Math.max(Math.floor(z * nz) + 1, Math.round((z + h) * nz)) && j < nz; j++) { const a = cells + cell * (i * nz + j); if (S[a] >= 0) { q += S[a]; t += S[a + 1]; } n++; } return n ? [q / n, t / n] : [0, 0]; }
  /** Srednia moc i prety kazdej kolumny rdzenia. */
  column(k) { const { grid, cells, cell } = this.L, [nx, nz] = grid, S = this.S; if (k >= nx) return [0, 0]; let s = 0, bad = 0; for (let z = 0; z < nz; z++) { const q = S[cells + cell * (k * nz + z)]; if (q < 0) bad++; else s += q; } return [bad > nz / 2 ? -1 : s / nz, S[cells + cell * nx * nz + k]]; }
}

/** Tasmy rejestratorow: 256 ostatnich probek kazdej z zapisywanych wielkosci. */
export class Past {
  constructor(THREE, rows) { this.rows = rows; this.a = new Float32Array(256 * Math.max(1, rows.length)); this.map = new THREE.DataTexture(this.a, 256, Math.max(1, rows.length), THREE.RedFormat, THREE.FloatType); this.map.needsUpdate = true; this.n = 0; this.left = 0; this.step = 3; }
  fill(sig) { this.rows.forEach((r, k) => this.a.fill(sig.get(r), 256 * k, 256 * (k + 1))); this.n = 0; this.left = 0; this.map.needsUpdate = true; }
  tick(sig, dtm, dt, tape) {
    // W przyspieszonym czasie papier idzie szybciej, ale nie szybciej niz dwadziescia probek na sekunde.
    this.step = Math.max(3, dt > 0 ? dtm / dt / 20 : 3); this.left += dtm / this.step; let k = 0;
    while (this.left >= 1 && k++ < 4) { this.left -= 1; this.n = (this.n + 1) % 256; this.rows.forEach((r, j) => { this.a[256 * j + this.n] = sig.get(r); }); this.map.needsUpdate = true; } this.left = Math.min(this.left, 0.999); tape.set(this.n, this.left, 100);
  }
}

const HOT = 2, WARM = 1, CALM = 0;
/** Okienka alarmowe: klucz, napis, warunek i waga. Napisy mowia to samo co komunikaty gry. `only` ogranicza je do niektorych reaktorow. */
export const ALARMS = [
  ['scram', 'SCRAM\npręty w rdzeniu', v => v.scram, HOT], ['power', 'Za duża moc', v => v.load > 1.12, HOT], ['period', 'Moc rośnie\nza szybko', v => v.rate > 0.05 && v.load > 0.02, HOT], ['high', 'Za wysokie\nciśnienie', (v, n) => v.p > 1.06 * n.p, HOT], ['low', 'Za niskie\nciśnienie', (v, n) => v.p < 0.86 * n.p, HOT],
  ['level', 'Mało wody\nw reaktorze', (v, n) => v.bare > 0 || v.level !== undefined && v.level < 0.86 * n.level, HOT], ['bare', 'Rdzeń wystaje\nz wody', v => v.bare > 0.01, HOT], ['fuel', 'Przegrzane\npaliwo', (v, n) => v.fuel > n.hot, HOT], ['melt', 'Paliwo\nsię topi', v => v.melted > 0, HOT], ['rods', 'Mało prętów\nw rdzeniu', v => !v.scram && v.rods < 12, HOT, ['rbmk']],
  ['stuck', 'Pręty\nsię zacięły', v => v.stuck, HOT, ['heavy']], ['pipe', 'Pęknięta rura', v => v.hole || v.ruptured, HOT], ['leak', 'Wyciek', v => v.leak > 5, HOT], ['box', 'Wyciek\ndo obudowy', v => v.box > 1.25 && !!v.has?.containment, HOT, ['bwr', 'pwr', 'heavy', 'sub']], ['h2', 'Wodór', v => v.h2 > 2, HOT], ['relief', 'Zawór bezpiecz.\notwarty', v => v.relief > 2, WARM],
  ['grid', 'Brak prądu\nz sieci', v => v.lost, HOT], ['dark', 'Brak zasilania\npomp', v => v.dark, HOT], ['diesel', 'Pracują generatory\nawaryjne', v => v.diesel, WARM], ['wet', 'Generatory\nzalane', v => v.wet && v.dark, HOT], ['battery', 'Pracują\nakumulatory', v => v.batteryOn, WARM],
  ['trip', 'Turbina odcięta', v => !!v.has?.turbine && v.rpm < 2900, WARM], ['off', 'Generator\npoza siecią', v => !!v.has?.generator && !v.grid, WARM], ['valve', 'Zawór parowy\nzamknięty', v => !!v.has?.main && v.mainOpen < 50, WARM], ['bypass', 'Obejście turbiny\notwarte', v => v.bypassOpen > 3, WARM], ['vacuum', 'Zła próżnia\nw skraplaczu', v => v.vac > 20, WARM],
  ['feed', 'Pompa zasilająca\nstoi', v => !!v.has?.feed && !v.feedOn, HOT], ['ring', 'Pompa obiegowa\nstoi', v => (v.has?.ring || v.has?.vessel?.inner) && v.known && !v.ringOn, HOT], ['cool', 'Pompa chłodząca\nstoi', v => !!v.has?.cool && !v.coolOn, WARM], ['inject', 'Wtrysk awaryjny\npracuje', v => v.inject > 1, WARM], ['stock', 'Kończy się woda\ndo wtrysku', v => v.stock < 15, HOT],
  ['quake', 'Trzęsienie ziemi', v => v.quake > 0.02, HOT], ['shell', 'Stopiony rdzeń\nprzebił zbiornik', v => v.fallen, HOT], ['blast', 'Wybuch\nw reaktorze', v => v.exploded || v.popped, HOT], ['run', 'Praca\nz małą mocą', v => !v.scram && v.load < 0.35, CALM],
];

/** Pilnuje okienek: nowe miga, dopoki operator go nie potwierdzi, potem swieci, dopoki trwa przyczyna. */
export class Watch {
  constructor(kind, sig) { this.sig = sig; this.list = ALARMS.filter(a => !a[4] || a[4].includes(kind)).map(([key, text, when, level]) => ({ key, text, when, level, state: 0 })); this.beat = 0; this.quiet = true; this.log = []; this.age = 0; this.test = 0; this.first = true; }
  get(key) { return this.list.find(a => a.key === key); }
  tick(v, n, dt, dead) {
    let fresh = false; if (v.again) { this.log.length = 0; for (const a of this.list) a.state = 0; this.quiet = true; this.first = true; }
    for (const a of this.list) { const on = !!a.when(v, n); if (on && !a.on) { this.log.unshift([v.t, a.text.replace('\n', ' '), a.level]); this.log.length = Math.min(this.log.length, 40); if (this.first) a.state = 2; else { a.state = a.level === CALM ? 2 : 1; if (a.state === 1) fresh = true; } } a.on = on; if (!on && a.state === 2) a.state = 0; } this.first = false;
    if (fresh) { this.quiet = false; this.age = 0; } this.age += dt; this.beat = (this.beat + dt * 1.6) % 1; this.test = Math.max(0, this.test - dt);
    const flash = this.beat < 0.55 ? 1 : 0.08; for (const a of this.list) this.sig.set(`al.${a.key}`, dead ? 0 : this.test > 0 ? 1 : a.state === 1 ? flash : a.state === 2 ? 1 : 0);
    this.fresh = this.list.some(a => a.state === 1); this.sig.set('al.any', dead ? 0 : this.fresh ? flash : 0); return fresh;
  }
  /** Czy brzeczyk ma teraz grac: milknie po skasowaniu, a sam po pol minuty. */
  get horn() { return !this.quiet && this.fresh && this.age < 30; }
  hush() { this.quiet = true; }
  accept() { this.quiet = true; for (const a of this.list) if (a.state === 1) a.state = a.on ? 2 : 0; }
}

/** Zwykla praca tej elektrowni: od niej zaleza konce skal i progi alarmow. */
export function normal(kind, mw) { const p = { rbmk: 69, bwr: 70.7, pwr: 150, heavy: 100, pebble: 69, pool: 1, test: 21, sub: 150, rocket: 31 }[kind] ?? 70, level = { rbmk: 11, bwr: 13.5, pool: 6.8, test: 2.7 }[kind] ?? 0; return { mw, mwe: ({ sub: 0.019, test: 0.085 }[kind] ?? 0.353) * mw, p, level, steam: 0.54 * mw, sg: kind === 'sub' || kind === 'pebble' ? 3 : 9, sgP: { pwr: 64, heavy: 47, sub: 64, pebble: 132 }[kind] ?? 0, ring: { pwr: 14, sub: 14, heavy: 9.5, pebble: 1, pool: 60 }[kind], cool: { pool: 60, test: 70 }[kind], hot: kind === 'rocket' ? 2680 : 1200 }; }
export { clamp, ZERO };
