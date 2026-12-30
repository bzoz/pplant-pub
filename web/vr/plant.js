// Jedna elektrownia: siatki, przekroje i stan z modelu przepisywany co klatke na karte graficzna.
import * as THREE from 'three';
import { shared, solidMaterial, clipped, Light } from './look.js';
import { tier } from './tier.js';
import { Soft } from './soft.js';
import { dress } from './climb.js';
import { build } from './build.js';
import { GROUP } from './solid.js';
import { Chunks, LIMIT, many } from './chunks.js';
import { partTable, Havoc } from './havoc.js';
import { makeShelter } from './shelter.js';
import { makeRibbons, makeWater, makeCore, makePlume, makeDrops, makeLeds, makeFlame } from './fluid.js';

export const CUTS = ['walls', 'containment', 'vessel', 'gear', 'pipes'];
/** Telefon liczy swiatlo na procesorze. */
const lamp = renderer => new (tier.phone ? Soft : Light)(renderer);
const ease = t => t * t * (3 - 2 * t);
/** Karta czyta stan po cztery liczby naraz, wiec miejsca elementow i rur w tablicy musza dzielic sie przez cztery. Gdy wspolnych liczb na jej poczatku jest inaczej (od burzy 89), reszta przesuwa sie o `gap` w ukladzie i w stanie. */
function align(L) {
  const gap = -L.head & 3; if (!gap) return 0; const walk = o => { for (const k in o) { const v = o[k]; if (v && typeof v === 'object') walk(v); else if (k === 'at' && v >= L.head) o[k] = v + gap; } };
  walk(L); L.len += gap; return gap;
}

export class Plant {
  constructor(renderer) {
    this.light = lamp(renderer); this.open = true;
    // Wstrzas rusza tylko siatkami makiety: znaczniki, panel i kamera stoja.
    this.root = new THREE.Group(); this.body = new THREE.Group(); this.root.add(this.body);
    this.on = Object.fromEntries(CUTS.map(k => [k, true]));
    this.t = Object.fromEntries(CUTS.map(k => [k, 1]));
    this.plane = 0; this.now = 0;
    this.pace = 1; this.going = 1; this.slow = 0;
    // Ile milisekund kosztuje sekunda modelu i ile wolno mu wziac z klatki.
    this.load = 0.6; this.most = 600; this.spare = 7;
  }
  /** Swiat po horyzont: jego drzewa rzucaja cien razem z budynkami, a wykop idzie za cieciem. */
  settle(world) { this.world = world; this._sun(); }
  _sun() { const l = this.light, w = this.world; l.more = view => { if (w.kind !== 'land') return; w.shade.uniforms.uView.value.copy(view); l.renderer.render(w.dark, l.camera); }; }
  /** Pod golym niebem albo (`false`) na prawdziwym stole, z wlasna podstawa. */
  outside(v) { if (this.open === v) return; this.open = v; if (this.c) { shared.uParts.value?.dispose(); shared.uParts.value = partTable(this.c, v); this.havoc.settle(v); } this.world.show(v); this.world.when(this.world.key, true); this.world.tick(0); this.havoc.step(this.S, 0); this._cut(); this.relight(); }
  /** Zamienia elektrownie; `model` to program z gry, a jego `read` przepisuje stan do podanej tablicy. */
  set(model) {
    // Materialy starej elektrowni ida do kosza po pierwszym obrazie nowej, zeby karta nie kompilowala tych samych programow od nowa.
    this.body.children.slice().forEach(m => { this.body.remove(m); m.geometry.dispose(); (this.worn ??= []).push(m.material); });
    this.model?.free();
    this.model = model;
    const L = this.layout = JSON.parse(model.layout()); this.gap = align(L); const c = this.c = build(L);
    const { index, list } = c.s.chunks(tier.cell); this.chunks = new Chunks(list);
    this.still = many(new THREE.Mesh(c.s.geometry(index), solidMaterial()), 2 * list.length);
    this.moving = new THREE.Mesh(c.m.geometry(c.s.parts.length - 1), solidMaterial(0, true));
    // Oboje oczu rysuje te same zakresy: wybiera je pierwszy przebieg klatki.
    const view = (mesh, chunks, part) => clipped(mesh, camera => { if (chunks.drawn) return; chunks.drawn = true; const r = this.light.renderer, xr = r.xr.isPresenting; chunks.pick(mesh, r, xr ? r.xr.getCamera() : camera, (this.limit ?? (xr ? LIMIT.xr : tier.limit)) * part); });
    view(this.still, this.chunks, 1);
    // Podstawa na stol i zaklad w prawdziwej skali: widac zawsze najwyzej jedno z nich.
    // Losy ich kawalkow leza w tej samej tablicy, za kawalkami makiety.
    let after = c.s.parts.length + c.m.parts.length - 2; this.extra = [c.stage, c.around].map(s => { if (!s.n) return null; const q = s.chunks(tier.cell); for (let i = 0; i < s.n; i++) if (s.part[i]) s.part[i] += after; after += s.parts.length - 1; const chunks = new Chunks(q.list), mesh = many(new THREE.Mesh(s.geometry(q.index), solidMaterial()), 2 * q.list.length); view(mesh, chunks, 0.35); return { mesh, chunks }; });
    clipped(this.moving);
    shared.uParts.value?.dispose(); shared.uParts.value = partTable(c, this.open);
    const size = c.records + c.used * 12, rows = Math.max(1, Math.ceil(size / 256));
    this.S = new Float32Array(rows * 256);
    shared.uState.value?.dispose();
    this.texture = shared.uState.value = new THREE.DataTexture(this.S, 64, rows, THREE.RGBAFormat, THREE.FloatType);
    this.kinds = [makeCore(c), makeRibbons(c), makeWater(c), makeLeds(c), makeDrops(c), makeFlame(c), makePlume(c), ...makeShelter(c)];
    const meshes = [this.still, this.moving, ...this.extra.map(e => e?.mesh), ...this.kinds, ...(this.havoc = new Havoc(c, this.open)).meshes].filter(Boolean);
    for (const m of meshes) { m.frustumCulled = false; m.matrixAutoUpdate = false; this.body.add(m); }
    const b = c.box, s = b.getSize(new THREE.Vector3());
    this.size = s; this.fit = Math.min(1.28 / s.x, 0.85 / s.z, 0.85 / s.y);
    // Przekroj rusza od przodu makiety: dalej nie ma juz czego ciac.
    const front = (...l) => Math.max(40, ...l) + 6, M = c.M, R = M.all('containment').map(i => i.hw + 26), D = c.houses.map(h => h.D + 20);
    this.front = { walls: front(...D, M.hull ? (M.hull.y1 - M.hull.y0) / 2 : 0), containment: front(...R), vessel: front(...M.all('vessel', 'pool', 'store', 'lid', 'reflector', 'tank').map(i => Math.max(i.hw, i.hh) + 20)), gear: front(...M.all('tower', 'condenser', 'boiler', 'injection').map(i => i.hw + 12)), pipes: 40 };
    this.reach = Math.max(...Object.values(this.front));
    this.world.set(this); this.world.tick(0);
    this.links = c.ribbons.filter(r => r.duct).map(r => this._link(r));
    this._cut(); this.clock = 0; this.cold = true;
    this.step(0);
    this.relight(); dress(this);
  }
  /** Oddaje model, zeby zbudowac makiete od nowa z innymi materialami. */
  give() { const m = this.model; this.model = null; this.light = lamp(this.light.renderer); this._sun(); return m; }
  /** Rysuje raz wszystko, takze to, co zwykle jest ukryte: programy karty graficznej maja powstac teraz, a nie w chwili wybuchu. */
  warm(draw) { this.cold = false; const back = this.havoc.rig(); draw(); back(); this.worn?.forEach(m => m.dispose()); this.worn = null; }
  /** Liczy cienie od nowa: przy nowej elektrowni i gdy przegladarka zgubi karte graficzna. */
  relight() {
    const { c } = this, f = c.core, extra = this.extra.filter(Boolean), [stage, around] = this.extra;
    if (stage) stage.mesh.visible = !this.open; if (around) around.mesh.visible = this.open; this.light.open = this.open; this.light.wide = c.wide ?? null;
    this.light.set([this.still, this.moving, ...extra.map(e => e.mesh)], c.box, c.lamps, f ? [f.cx, f.cy, 0, 150] : [0, -1e4, 0, 1], f ? [f.cx, 0, (c.M.find('vessel') ?? c.M.find('pool') ?? f).hw + 60] : [0, 0, 0], this.now, m => { const q = m === this.still ? this.chunks : extra.find(e => e.mesh === m)?.chunks; if (!q) return null; const d = many(new THREE.Mesh(m.geometry), q.list.length); q.whole(d); d.chunks = q; d.visible = m.visible; return d; });
  }
  /** Kanal wymiennika bierze ruch i cieplo od rur, ktore do niego wchodza. */
  _link(r) {
    const { item, pace, warm } = r.duct, P = this.c.M.pipes, h = this.c.M.head;
    if (item.kind === 'heater') return this._feed(r);
    const side = item.kind === 'boiler' ? [3, 4] : [3, 2], a = P.find(p => p.ends[1][0] === item.id && p.ends[1][1] === side[0]) ?? P.find(p => p.ends.some(e => e[0] === item.id && e[1] === side[0])), b = P.find(p => p.ends.some(e => e[0] === item.id && e[1] === side[1]));
    return S => {
      const o = r.at, wet = a ? S[a.at + 10] : 1, k0 = a ? S[a.at + 2] : S[13], k1 = b ? S[b.at + 1] : S[14], v = a ? S[a.at] : S[15] * 60;
      S[o] = v * pace; S[o + 1] = k0 + (k1 - k0) * warm[0]; S[o + 2] = k0 + (k1 - k0) * warm[1]; S[o + 3] = wet ? 0 : S[a.at + 3]; S[o + 4] = 0; S[o + 5] = 0;
      S[o + 6] = wet && (h ? S[15] > 0 || item.kind === 'boiler' : 1) ? r.len + 1 : 0; S[o + 7] = -1e6; S[o + 8] = 0; S[o + 9] = 1e6; S[o + 10] = 1; S[o + 11] = 0;
    };
  }
  /** Rurki podgrzewacza niosa wode zasilajaca: z tej strony, z ktorej wchodzi, zimniejsza, a za nimi cieplejsza. */
  _feed(r) {
    const { item, pace, warm } = r.duct, P = this.c.M.pipes, at = p => p.ends.findIndex(e => e[0] === item.id && e[1] < 2), l = P.filter(p => at(p) >= 0);
    const into = l.find(p => at(p) === 1), out = l.find(p => at(p) === 0), one = into ?? out, x = p => item.sockets[p.ends[at(p)][1]].at[0], left = into ? x(into) < item.cx : out ? x(out) > item.cx : true;
    return S => {
      const o = r.at, a = into ? S[into.at + 2] : S[one?.at + 1] || 0, b = out ? S[out.at + 1] : a, wet = one ? S[one.at + 10] : 0, [k0, k1] = left ? [a, b] : [b, a];
      S[o] = (one ? S[one.at] : 0) * pace * (left ? 1 : -1); S[o + 1] = k0 + (k1 - k0) * warm[0]; S[o + 2] = k0 + (k1 - k0) * warm[1]; S[o + 3] = 0; S[o + 4] = 0; S[o + 5] = 0;
      S[o + 6] = wet ? r.len + 1 : 0; S[o + 7] = -1e6; S[o + 8] = 0; S[o + 9] = 1e6; S[o + 10] = 1; S[o + 11] = 0;
    };
  }
  step(dt) {
    const m = this.model, c = this.c, S = this.S; if (m.live) return this._take(m.dt);
    // Duze tempo zwalnia samo, gdy urzadzenie nie nadaza z liczeniem, i na chwile, gdy dzieje sie cos waznego.
    const pace = this.slow > 0 ? Math.min(this.pace, 1) : Math.min(this.pace, this.most), t = performance.now();
    // Koszt kroku skacze, gdy w rdzeniu duzo sie dzieje, wiec duzy krok idzie w czesciach i konczy sie razem z czasem klatki.
    const parts = pace > 20 && dt > 0 ? 6 : 1; let k = 0; m.pace(pace); do { m.step(dt / parts); k++; } while (k < parts && performance.now() - t < this.spare);
    const done = pace * k / parts; this.going = Math.min(pace, parts > 1 ? this.going + (done - this.going) * 0.08 : pace);
    if (pace > 1 && dt > 0) { this.load += ((performance.now() - t) / (done * dt) - this.load) * 0.1; this.most = Math.max(2, Math.min(600, this.spare / Math.max(1e-4, this.load * dt))); }
    this._take(this.pace > 0 ? dt : 0);
  }
  _read() { const { S, gap, model, layout: { head, len } } = this; model.read(S, len - gap); if (gap) S.copyWithin(head + gap, head, len - gap).fill(0, head, head + gap); }
  /** Przepisuje stan z modelu na karte graficzna. `live` to czas, ktory minal na ekranie; zero w pauzie. */
  _take(live) {
    const c = this.c, S = this.S; this._read();
    // Niektore awarie zaczynaja od poczatku same: poznaje sie to po zegarze.
    if (S[0] < (this.clock ?? 0) - 1e-3) this._fresh(); this.clock = S[0];
    c.drives.forEach((f, k) => { const o = c.free + k; S[o] = f(S, live, S[o]); });
    for (const f of this.links) f(S);
    for (const r of c.ribbons) { const v = S[r.at]; S[r.phase] = (S[r.phase] + Math.sign(v) * Math.min(Math.abs(v), 240) * live) % 22800; }
    this.texture.needsUpdate = true;
    this.world.people(live, S[84]); this.world.weather(live, Math.max(S[88], this.gale ?? 0), S[28] > 0.5, (...a) => this.havoc.say(...a)); shared.uTime.value += live; this.slow = Math.max(0, this.slow - live, this.havoc.step(S, live)); if (this.havoc.scorch) this.world.u.uScorch.value.set(...this.havoc.scorch);
    const b = Math.min(1.6, S[26]), hot = Math.min(1, Math.max(0, (S[11] - 1200) / 1500));
    shared.uGlow.value.setRGB(0.05 * b + 0.8 * hot, 0.32 * b + 0.17 * hot, 1.5 * b + 0.02 * hot);
  }
  /** Gra pokazuje te elektrownie dopiero teraz albo po przerwie: ruiny i dym maja wygladac tak, jakby strona patrzyla od poczatku. */
  join() { this._read(); if (this.havoc.join(this.S)) this.flew = true; this.clock = this.S[0]; }
  /** Ta sama elektrownia od poczatku: ruiny znikaja. */
  again() { this.model.again(); this.pace = 1; this.step(0); }
  _fresh() { if (this.havoc.clear()) this.flew = true; this.slow = 0; }
  toggle(k, v = !this.on[k]) { this.on[k] = v; }
  all(v) { for (const k of CUTS) this.on[k] = v; }
  _cut() {
    for (const k of CUTS) { const t = this.t[k], f = this.front[k], z = f + (Math.max(-f, Math.min(this.now, f - 1)) - f) * ease(t); shared.uCut.value[GROUP[k]] = t <= 0 ? 1e6 : z; }
    // Stropy ida za sciana, ale nie spod maszyn, ktore stoja na nich cale.
    const C = shared.uCut.value, deep = Math.min(C[GROUP.gear], 95); C[GROUP.floor] = Math.max(C[GROUP.walls], deep); C[GROUP.base] = Math.max(C[GROUP.containment], deep);
    // Ziemia pod budynkiem otwiera sie dopiero, gdy wszystko nad nia jest przeciete.
    C[GROUP.slab] = this.open ? Math.max(C[GROUP.walls], C[GROUP.containment], C[GROUP.vessel], C[GROUP.gear]) : 1e6; this.world.dig(C[GROUP.slab]);
  }
  /** Plynne przejscie przekrojow; cien idzie za nim w kazdej klatce, a swiatlo rozproszone na koniec. */
  tick(dt, count) {
    let moved = this.world.tick(dt);
    for (const k of CUTS) { const to = this.on[k] ? 1 : 0; if (this.t[k] !== to) { this.t[k] = to > this.t[k] ? Math.min(1, this.t[k] + dt * 1.1) : Math.max(0, this.t[k] - dt * 1.1); moved = true; } }
    if (Math.abs(this.plane - this.now) > 0.05) { this.now += (this.plane - this.now) * Math.min(1, dt * 14); moved = true; } else if (this.now !== this.plane) { this.now = this.plane; moved = true; }
    // Lecace kawalki tez rzucaja cien, a gdy spadna, swiatlo rozproszone liczy sie od nowa. Na klatke idzie najwyzej jeden taki przebieg.
    const fly = this.havoc.flying, land = this.flew && !fly; this.flew = fly;
    if (moved) { this._cut(); shared.uMaskZ.value = 1e9; this.stale = 0.12; } else if (land) this.stale = 0.02;
    // Obrys ciecia opisuje to, co stoi: dopoki cos leci, nikt go nie czyta.
    if (fly) shared.uMaskZ.value = 1e9;
    if (moved || fly || land) this.light.cast();
    else if (this.stale > 0) { if ((this.stale -= dt) <= 0) { this.light.start(); this.light.section(this.now); } }
    else this.light.tick(dt, tier.light ? 1 : count);
    this.havoc.sway(this.body.position);
  }
  /** Oko w ukladzie makiety: wolane po ustawieniu jej na miejscu. */
  aim() { this.chunks.drawn = false; for (const e of this.extra) if (e) e.chunks.drawn = false; this.havoc.puffs.draw(this.chunks.eye); this.root.updateWorldMatrix(true, false); shared.uInv.value.copy(this.root.matrixWorld).invert(); }
}
