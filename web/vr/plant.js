// Jedna elektrownia: siatki, przekroje i stan z modelu przepisywany co klatke na karte graficzna.
import * as THREE from 'three';
import { shared, fate, solidMaterial, clipped, Light, OTWORY } from './look.js';
import { tier, oddech } from './tier.js';
import { Soft } from './soft.js';
import { dress, skoraPomostow } from './climb.js';
import { build } from './build.js';
import { GROUP } from './solid.js';
import { Chunks, LIMIT, many } from './chunks.js';
import { obrotowe, przesun } from './sito.js';
import { partTable, Havoc } from './havoc.js';
import { makeShelter } from './shelter.js';
import { makeBlask } from './paliwo.js';
import { przeszkody } from './pomosty.js';
import { kroki, pomosty } from './uklad.js';
import { wnetrzeChlodni } from './komin.js';
import { znaczniki, materialSpaceru } from './otuliny.js';
import { makeRibbons, makeWater, makeCore, makePlume, makeDrops, makeLeds, makeFlame } from './fluid.js';

export const CUTS = ['walls', 'containment', 'vessel', 'gear', 'pipes'];
/** Telefon liczy swiatlo na procesorze. */
const lamp = renderer => new (tier.phone ? Soft : Light)(renderer);
const ease = t => t * t * (3 - 2 * t);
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
  /**
   * Najdluzsze obliczenia na zapas, z oddechem po kazdym: gogle i telefon licza je sekundami, a strona, ktora tyle nie odpowiada, dostaje od przegladarki okno
   * z pytaniem, czy ja zamknac. `set` i `pomosty` biora gotowe, jezeli uklad jest ten sam, a bez tego licza same.
   */
  async gotuj(tekst) { const c = build(JSON.parse(tekst)); await oddech(); const k = c.s.chunks(tier.cell, this.sito?.dla(c).klucz); await oddech(); this.zapas = { tekst, c, k, grunt: this.world.grunt(c) }; await oddech(); }
  async gotujPomosty() { const { c } = this; if (this.kladki !== undefined) return; const g = kroki(c); for (;;) { const r = g.next(); await oddech(); if (r.done) { this.zapasPomostow = { c, k: r.value }; return; } if (this.c !== c) return; } }
  /** Zamienia elektrownie; `model` to program z gry, a jego `read` przepisuje stan do podanej tablicy. */
  set(model) {
    // Materialy starej elektrowni ida do kosza po pierwszym obrazie nowej, zeby karta nie kompilowala tych samych programow od nowa.
    this.spaceruj(null); this.kladki = undefined; this.kladka = this.kladkaKawalki = null; this.wSpacerze = [];
    this.body.children.slice().forEach(m => { this.body.remove(m); m.geometry.dispose(); (this.worn ??= []).push(m.material); });
    this.model?.free();
    this.model = model;
    const tekst = model.layout(), z = this.zapas?.tekst === tekst ? this.zapas : null, L = this.layout = JSON.parse(tekst), c = this.c = z?.c ?? build(L); this.zapas = this.zapasPomostow = null; shared.uJasno.value = c.zgodna ? 1 : 0;
    // Z sitem kawalki dziela sie jeszcze wedlug pomieszczen, a ruchome czesci wedlug tego, co je rusza.
    const sito = this.sito?.dla(c), { index, list } = z?.k ?? c.s.chunks(tier.cell, sito?.klucz); this.chunks = new Chunks(list); this.kawalki = [this.chunks]; this.ruchome = null;
    this.still = many(new THREE.Mesh(c.s.geometry(index), solidMaterial()), 2 * list.length);
    const r = sito && c.m.chunks(1e5, sito.ruch(c.m)); if (r) { for (const q of r.list) q.ruch = c.m.move.slice(4 * r.index[3 * q.at], 4 * r.index[3 * q.at] + 4); this.ruchome = this._calosc(obrotowe(r.list)); }
    this.moving = new THREE.Mesh(c.m.geometry(c.s.parts.length - 1, r?.index), solidMaterial(0, true)); if (r) many(this.moving, 2 * r.list.length);
    // Oboje oczu rysuje te same zakresy: wybiera je pierwszy przebieg klatki.
    const view = this.widok = (mesh, chunks, part) => clipped(mesh, camera => { if (chunks.drawn) return; chunks.drawn = true; const r = this.light.renderer, xr = r.xr.isPresenting; chunks.pick(mesh, r, xr ? r.xr.getCamera() : camera, (this.limit ?? (!xr ? tier.limit : this.sito ? this.sito.budzet(LIMIT.gogle) : LIMIT.xr)) * part); });
    view(this.still, this.chunks, 1);
    // Podstawa na stol i zaklad w prawdziwej skali: widac zawsze najwyzej jedno z nich.
    // Losy ich kawalkow leza w tej samej tablicy, za kawalkami makiety.
    let after = c.s.parts.length + c.m.parts.length - 2; this.extra = [c.stage, c.around].map(s => { if (!s.n) return null; const q = s.chunks(tier.cell); for (let i = 0; i < s.n; i++) if (s.part[i]) s.part[i] += after; after += s.parts.length - 1; const chunks = new Chunks(q.list); this.kawalki.push(chunks); const mesh = many(new THREE.Mesh(s.geometry(q.index), solidMaterial()), 2 * q.list.length); view(mesh, chunks, 0.35); return { mesh, chunks }; });
    if (this.ruchome) view(this.moving, this.ruchome, Infinity); else clipped(this.moving); for (const q of this.kawalki) q.sito = this.sito;
    shared.uParts.value?.dispose(); shared.uParts.value = partTable(c, this.open);
    const size = c.records + c.used * 12, rows = Math.max(1, Math.ceil(size / 256));
    this.S = new Float32Array(rows * 256);
    shared.uState.value?.dispose();
    this.texture = shared.uState.value = new THREE.DataTexture(this.S, 64, rows, THREE.RGBAFormat, THREE.FloatType);
    this.kinds = [makeCore(c), makeRibbons(c), makeWater(c), makeLeds(c), makeDrops(c), makeFlame(c), makePlume(c), makeBlask(c), ...makeShelter(c)]; this.dalekie = [this.kinds[4], this.kinds[6]].filter(Boolean);
    const meshes = [this.still, this.moving, ...this.extra.map(e => e?.mesh), ...this.kinds, ...(this.havoc = new Havoc(c, this.open)).meshes].filter(Boolean);
    for (const m of meshes) { m.frustumCulled = false; m.matrixAutoUpdate = false; this.body.add(m); }
    const b = c.box, s = b.getSize(new THREE.Vector3());
    this.size = s; this.fit = Math.min(1.28 / s.x, 0.85 / s.z, 0.85 / s.y);
    // Przekroj rusza od przodu makiety: dalej nie ma juz czego ciac.
    const front = (...l) => Math.max(40, ...l) + 6, M = c.M, R = M.all('containment').map(i => i.hw + 26), D = c.houses.map(h => h.D + 20);
    this.front = { walls: front(...D, M.hull ? (M.hull.y1 - M.hull.y0) / 2 : 0), containment: front(...R), vessel: front(...M.all('vessel', 'pool', 'store', 'lid', 'reflector', 'tank').map(i => Math.max(i.hw, i.hh) + 20)), gear: front(...M.all('tower', 'condenser', 'boiler', 'injection').map(i => i.hw + 12)), pipes: 40 };
    this.reach = Math.max(...Object.values(this.front));
    this.world.set(this, z?.grunt); this.world.tick(0);
    this.links = c.ribbons.filter(r => r.duct).map(r => this._link(r));
    this._cut(); this.clock = 0; this.cold = true;
    this.step(0);
    this.sito?.nowa(this); this.relight(); dress(this);
  }
  /** Kawalki rysowane w calosci takze do cieni; bez budzetu, bo jest ich malo. */
  _calosc(list) { const q = new Chunks(list); q.pelne = true; q.sito = this.sito; this.kawalki.push(q); return q; }
  /** Oddaje model, zeby zbudowac makiete od nowa z innymi materialami. */
  give() { const m = this.model; this.model = null; this.light = lamp(this.light.renderer); this._sun(); return m; }
  /** Rysuje raz wszystko, takze to, co zwykle jest ukryte: programy karty graficznej maja powstac teraz, a nie w chwili wybuchu. */
  warm(draw) { this.cold = false; const back = this.havoc.rig(); draw(); back(); this.worn?.forEach(m => m.dispose()); this.worn = null; }
  /** Liczy cienie od nowa: przy nowej elektrowni i gdy przegladarka zgubi karte graficzna. */
  relight() {
    const { c, kladka: kl } = this, f = c.core, extra = this.extra.filter(Boolean), [stage, around] = this.extra, widac = kl?.visible; if (kl) kl.visible = true;
    if (stage) stage.mesh.visible = !this.open; if (around) around.mesh.visible = this.open; this.light.open = this.open; this.light.wide = c.wide ?? null;
    this.light.set([this.still, this.moving, ...extra.map(e => e.mesh), ...(kl ? [kl] : [])], c.box, c.lamps, f ? [f.cx, f.cy, 0, 150] : [0, -1e4, 0, 1], f ? [f.cx, 0, (c.M.find('vessel') ?? c.M.find('pool') ?? f).hw + 60] : [0, 0, 0], this.now, m => { const q = m === this.still ? this.chunks : m === this.moving ? this.ruchome : m === kl ? this.kladkaKawalki : extra.find(e => e.mesh === m)?.chunks; if (!q) return null; const d = many(new THREE.Mesh(m.geometry), q.list.length); q.whole(d); d.chunks = q; d.visible = m.visible; return d; }); if (kl) kl.visible = widac;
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
  _read() { this.model.read(this.S, this.layout.len); }
  /** Przepisuje stan z modelu na karte graficzna. `live` to czas, ktory minal na ekranie; zero w pauzie. */
  _take(live) {
    const c = this.c, S = this.S; this._read();
    // Niektore awarie zaczynaja od poczatku same: poznaje sie to po zegarze.
    if (S[0] < (this.clock ?? 0) - 1e-3) this._fresh(); this.clock = S[0];
    c.drives.forEach((f, k) => { const o = c.free + k; S[o] = f(S, live, S[o]); });
    for (const f of this.links) f(S);
    this._dziury(S);
    for (const r of c.ribbons) { const v = S[r.at]; S[r.phase] = (S[r.phase] + Math.sign(v) * Math.min(Math.abs(v), 240) * live) % 22800; }
    this.texture.needsUpdate = true;
    this.world.people(live, S[84]); this.world.weather(live, Math.max(S[88], this.gale ?? 0), S[28] > 0.5, (...a) => this.havoc.say(...a)); shared.uTime.value += live; this.slow = Math.max(0, this.slow - live, this.havoc.step(S, live)); if (this.havoc.scorch) this.world.u.uScorch.value.set(...this.havoc.scorch);
    // Na schemacie wode w reaktorze widac po barwie jej ciepla, a blekit swieci tylko w samym rdzeniu.
    const b = Math.min(1.6, S[26]) * (c.zgodna ? 0.3 : 1), hot = Math.min(1, Math.max(0, (S[11] - 1200) / 1500));
    shared.uGlow.value.setRGB(0.05 * b + 0.8 * hot, 0.32 * b + 0.17 * hot, 1.5 * b + 0.02 * hot);
  }
  /** Otwory w scianach: stale przejscia i te, ktore otwiera dopiero wymiana paliwa. Gdy przestawia sie dach albo rusza hak, cienie licza sie od nowa. */
  _dziury(S) {
    const l = this.c.otwory, h = this.c.hala, sa = l.map(o => !o.gdy || o.gdy(S)); if (!l.length && !h) return; const k = sa.join();
    if (k !== this.klucz) { this.klucz = k; this.stale = 0.05; for (let n = 0; n < OTWORY; n++) { const o = sa[n] && l[n]; if (o) { shared.uOtwory.value[n].set(o.x0, o.y0, o.x1, o.y1); shared.uOtworyZ.value[n].set(o.z0, o.z1); } else shared.uOtwory.value[n].set(1, 0, 0, 0); } }
    if (h) { const v = S[h.at + 4] * 1.3 + S[h.at + 5] + S[h.at + 35] + S[h.at + 33] + 50 * (S[h.at + 2] + S[h.at + 32] + S[h.at + 34]); if (Math.abs(v - (this.hak ?? v)) > 2) { this.hak = v; this.stale = 0.12; if (!tier.phone && performance.now() - (this.cien ?? 0) > 60) { this.cien = performance.now(); this.rusza = true; } } else this.hak ??= v; }
  }
  /** Gra pokazuje te elektrownie dopiero teraz albo po przerwie: ruiny i dym maja wygladac tak, jakby strona patrzyla od poczatku. */
  join() { this._read(); if (this.havoc.join(this.S)) this.flew = true; this.clock = this.S[0]; }
  /** Ta sama elektrownia od poczatku: ruiny znikaja. */
  again() { this.model.again(); this.pace = 1; this.step(0); }
  _fresh() { if (this.havoc.clear()) this.flew = true; this.slow = 0; }
  toggle(k, v = !this.on[k]) { this.on[k] = v; }
  all(v) { for (const k of CUTS) this.on[k] = v; }
  // ---- Spacer po modelu ------------------------------------------------------------------------------------------
  /** Pomosty, schody i mury dla spaceru; powstaja raz, przy pierwszym wejsciu. Swiatlo na nie pada, ale same cienia nie rzucaja, bo z zewnatrz ich nie ma. */
  pomosty() {
    if (this.kladki !== undefined) return this.kladki; const z = this.zapasPomostow, k = this.kladki = z?.c === this.c ? z.k : pomosty(this.c); this.zapasPomostow = null; if (!k) return null; przeszkody(this.c, k); const q = this.sito && k.s.chunks(tier.cell, this.sito.dla(this.c).klucz), m = this.kladka = new THREE.Mesh(znaczniki(k, k.s.geometry(q?.index)), skoraPomostow(this) ?? materialSpaceru(this.c.M.floor)); k.s = null; m.userData.bezCienia = true;
    if (q) { many(m, 2 * q.list.length); this.widok(m, this.kladkaKawalki = this._calosc(q.list), Infinity); } else clipped(m); this.doklej(m); if (k.chlodnia) for (const q of wnetrzeChlodni(this.c, k.chlodnia)) { q.userData.wieza = true; this.doklej(q); q.visible = false; } this.relight(); return k;
  }
  /** To, co widac tylko w spacerze. */
  doklej(m) { m.frustumCulled = false; m.matrixAutoUpdate = false; m.visible = !!this.tryb; this.wSpacerze.push(m); this.body.add(m); }
  wyrzuc(m) { this.wSpacerze = this.wSpacerze.filter(q => q !== m); this.body.remove(m); m.geometry.dispose(); m.material.dispose(); }
  /**
   * `dom`: gracz stoi w srodku i wszystko wokol niego jest cale i zamkniete; tylko swiatlo liczy sie dalej jak dla makiety otwartej od przodu.
   * `dwor`: pod golym niebem wszystko stoi cale. `null`: koniec spaceru. `zaraz` pomija plynne przejscie.
   */
  spaceruj(tryb, zaraz = false, pomosty = true, wieza = false) {
    this.wieza = !!tryb && wieza;
    // Deszcz i para sa w chlodni inne z bliska niz z zewnatrz.
    for (const m of this.dalekie ?? []) m.visible = !(tryb && wieza); for (const q of [this.chunks, ...this.extra?.map(e => e?.chunks) ?? []]) if (q) q.bez = tryb && wieza ? 'zraszacz' : null;
    const c = this.c; if (tryb && !this.tryb) { this.przedtem = { on: { ...this.on }, plane: this.plane }; this.plane = this.now = 0; fate.uCut.value = Float32Array.from(shared.uCut.value); }
    if (!tryb) { if (!this.tryb) return; this.tryb = null; if (c) c.spacer = false; fate.uCut.value = shared.uCut.value; Object.assign(this.on, this.przedtem.on); this.plane = this.now = this.przedtem.plane; for (const k of CUTS) this.t[k] = this.on[k] ? 1 : 0; for (const m of this.wSpacerze) m.visible = false; if (this.S) { this._dziury(this.S); this._cut(); this.stale = 0.02; this.light.cast(); } return; }
    const zmiana = tryb !== this.tryb; this.tryb = tryb; c.spacer = pomosty; for (const m of this.wSpacerze) m.visible = pomosty && (wieza || !m.userData.wieza); if (!zmiana && !zaraz) return; this.all(tryb === 'dom'); if (zaraz) { for (const k of CUTS) this.t[k] = this.on[k] ? 1 : 0; this._dziury(this.S); this._cut(); if (zmiana) { this.light.cast(); this.stale = 0.02; } }
  }
  _cut() {
    for (const k of CUTS) { const t = this.t[k], f = this.front[k], z = f + (Math.max(-f, Math.min(this.now, f - 1)) - f) * ease(t); fate.uCut.value[GROUP[k]] = t <= 0 ? 1e6 : z; }
    // Stropy ida za sciana, ale nie spod maszyn, ktore stoja na nich cale.
    const C = fate.uCut.value, deep = Math.min(C[GROUP.gear], 95); C[GROUP.floor] = Math.max(C[GROUP.walls], deep); C[GROUP.base] = Math.max(C[GROUP.containment], deep);
    // Ziemia pod budynkiem otwiera sie dopiero, gdy wszystko nad nia jest przeciete.
    C[GROUP.slab] = this.open ? Math.max(C[GROUP.walls], C[GROUP.containment], C[GROUP.vessel], C[GROUP.gear]) : 1e6; this.world.dig(this.tryb ? 1e6 : C[GROUP.slab]);
    if (this.tryb) shared.uCut.value.fill(1e6);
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
    const rusza = this.rusza; this.rusza = false; if (moved || fly || land || rusza) this.light.cast();
    else if (this.stale > 0) { if ((this.stale -= dt) <= 0) { this.light.start(); this.light.section(this.now); } }
    else this.light.tick(dt, tier.light ? 1 : count, this.sito && this.light.renderer.xr.isPresenting ? 5 : 1);
    this.havoc.sway(this.body.position);
  }
  /** Oko w ukladzie makiety: wolane po ustawieniu jej na miejscu. */
  aim() { for (const q of this.kawalki ?? []) q.drawn = false; if (this.ruchome) przesun(this.ruchome.list, this.S); this.havoc.puffs.draw(this.chunks.eye); this.root.updateWorldMatrix(true, false); shared.uInv.value.copy(this.root.matrixWorld).invert(); }
}
