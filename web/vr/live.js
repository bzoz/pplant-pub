// Swiat 3D w samej grze. Gra liczy elektrownie i rysuje caly interfejs na przezroczystym plotnie, a tu, pod nim, stoi ta sama elektrownia:
// w kazdej klatce dostaje stan z gry i od razu sie rysuje, wiec oba plotna pokazuja te sama chwile. W goglach jest odwrotnie: gracz stoi
// w tym swiecie, a plotno gry trzyma jak tablet.
import * as THREE from 'three';
import { Stage, powod } from './stage.js';
import { shared } from './look.js';
import { tier } from './tier.js';
import { Keeper, stats, DIAG } from './forge.js';
import { Climber, report } from './climb.js';
import { lines } from './diag.js';
import { Desk } from './desk.js';
import { Sound } from './sound.js';
import { beat } from './havoc.js';
import { STYL } from './styl.js';
import { tr, setEnglish, isEnglish } from './words.js';

beat.second = 1.6;

const HOURS = ['day', 'dusk', 'night'], KEYS = ['clientX', 'clientY', 'screenX', 'screenY', 'button', 'buttons', 'ctrlKey', 'shiftKey', 'altKey', 'metaKey'];
/** Klopoty, o ktorych gra mowi graczowi: patrz `App::deep_hear`. */
const FAULTS = { net: 1, blocked: 2, none: 3, weak: 4, tap: 5 };
/** Ile czasu [ms] ukryty swiat czeka gotowy, zanim odda pamiec karty. */
const KEEP = () => tier.light ? 20e3 : 300e3;

/** W miejscu modelu: stan przychodzi z gry. */
class Feed {
  constructor(text, post) { this.text = text; this.post = post; this.live = true; this.dt = 0; this.born = -1; }
  layout() { return this.text; }
  read(S) { const now = this.post.state; S.set(now.subarray(0, Math.min(S.length, now.length))); }
  free() {}
  /** Klawisze nastawni: ich stan sklada gra (src/app/reach.rs). */
  panel() { return this.post.desk ?? '{"faults":[],"events":[],"clock":""}'; }
  /** Nazwa i liczby elementu prosto z gry. */
  info(id) { return this.post.game?.element(id) ?? null; }
}

/** Plotno gry lezy nad swiatem i to ono dostaje mysz i palce. Kamera slucha tej podkladki, a trafia na nia tylko to, co gra uzna za ruch nad swiatem. */
class Pad extends EventTarget {
  constructor() { super(); this.style = {}; this.box = { x: 0, y: 0, w: 1, h: 1 }; }
  get clientWidth() { return this.box.w; }
  get clientHeight() { return this.box.h; }
  getBoundingClientRect() { const { x, y, w, h } = this.box; return { left: x, top: y, right: x + w, bottom: y + h, width: w, height: h, x, y }; }
  getRootNode() { return document; }
  get ownerDocument() { return document; }
  setPointerCapture() {}
  releasePointerCapture() {}
  hasPointerCapture() { return false; }
}

export class Live extends Stage {
  /** `over` to plotno gry, ktore dostaje mysz i palce, a `post` to ostatnie wiadomosci od niej (web/bryla.js). */
  constructor(over, post) {
    for (const [w, f] of [[500, 'Medium'], [600, 'SemiBold']]) document.fonts.add(new FontFace('Barlow', `url(${new URL(`./font/Barlow-${f}.ttf`, import.meta.url)})`, { weight: w }));
    const pad = new Pad(); super(pad); this.pad = pad; this.post = post; this.place = { x: 0, y: 0, w: 2, h: 2, free: [0, 0, 2, 2] }; this.told = this.key = ''; this.queue = []; this.held = new Set(); this.part = 0.05; this.ready = false; this.trouble = '';
    this.box = document.createElement('div'); this.box.id = 'swiat'; this.box.hidden = true; document.body.append(this.box); this.sound = new Sound([]); this.sound._start();
    this.keeper = new (tier.phone ? Climber : Keeper)(this.box, {
      tick: p => { this.keeper.pause(); this.part = 0.05 + 0.55 * p; }, up: r => this._up(r), mend: () => { this.mend(); this.late = true; }, idle: () => !this.on,
      down: () => { this.ready = false; this.part = 0.05; if (this.xr?.mode) this.leave(); this.walk?.porzuc(); this._hush(); }, fail: code => { clearTimeout(this.keeper.later); if (this.on) this.trouble = code ?? 'weak'; this.once = true; },
    });
    // Zdarzenia czekaja na najblizsza klatke: dopiero gra wie, czy pod palcem jest przycisk, czy swiat.
    const keep = e => { if (this.on) this.queue.push(e); }; for (const k of ['pointerdown', 'pointermove', 'pointerup', 'pointercancel', 'wheel']) over.addEventListener(k, keep, { passive: true });
    this._sign();
  }
  /** Gra i diagnoza maja patrzec na ten swiat, ktory widac: drugi, w innym wygladzie, moze czekac obok bez karty. */
  _sign() {
    window.diorama = { THREE, app: this, shared, stats, tier, keeper: this.keeper, get plant() { return this.app.plant; }, get renderer() { return this.app.renderer; } };
    if (DIAG && window.grafika) window.grafika.world = () => lines(this.keeper.renderer?.getContext(), true, () => this.load ? [...(tier.phone ? report() : []), `${Math.round(this.rate)} ${tr('kl/s')}, ×${this.sharp?.k ?? 1}, ${this.load.calls} ${tr('rysowań')}, ${Math.round(this.load.triangles / 1000)}k ${tr('trójkątów')}`] : []);
  }
  /** Ten swiat ustepuje drugiemu wygladowi: od razu oddaje karte i miejsce na stronie, a zwraca to, jak patrzy gracz. */
  yield() { const o = { ...this.gaze(), hour: this.hour, lit: this.lit, dim: this.dim, key: this.world.key }; this.rest(); clearTimeout(this.gone); this.keeper.rest(); this.box.remove(); this.plant.gale = 0; return o; }
  /** Drugi swiat zaczyna dokladnie od tego. */
  take(o) { this.back = o; this.key = this.told = ''; this.once = false; document.body.append(this.box); this._sign(); }
  desk() { return new Desk(this); }
  room() { return this.place; }
  async _up(r) {
    const t = performance.now(); this._place(); if (this.post.json && this.plant) this.plant.model = null; this.stage(r); if (this.post.json) this._build(); this._return(); stats.times.budowa = performance.now() - t;
    await this.wake(p => { this.keeper.pause(); this.part = 0.62 + 0.38 * p; }); stats.times.shadery = performance.now() - t - stats.times.budowa; this.ready = this.late = true; return this;
  }
  _build() { const first = !this.plant.layout; this._set(new Feed(this.post.json, this.post)); this.post.json = null; this.wait = undefined; if (first) this.world.when(this._hour() ?? 'day', true); this.late = true; }
  _return() { const o = this.back; if (!o || !this.plant.layout) return; const { hour, lit, dim, key } = o; Object.assign(this, { hour, lit, dim }); this.regard({ ...o, hour: key }); this.back = null; this.walks = o.walk; }
  zmien(styl) { this.post.look?.(styl); }
  /** Pore dnia wybiera dyzur, a poza nim gracz. Awaria, ktora zdarzyla sie w nocy, sama wlacza noc, a po niej wraca to, co bylo. */
  _hour() {
    const m = this.post.meta, night = m[17] > 0.5; if (night !== !!this.dim) { this.dim = night; if (night) { this.lit = this.hour ?? this.world.key ?? 'day'; this.hour = 'night'; } else if (this.hour === 'night') this.hour = this.lit; }
    return m[13] >= 0 ? HOURS[m[13]] : this.hour;
  }
  /** Gdzie na stronie lezy swiat: pod polem rysunku. */
  _place() {
    const m = this.post.meta, k = this.dpi = m[1], [x, y, w, h] = m.subarray(2, 6), c = m.subarray(6, 10); this.wide = { x, y, w, h };
    const p = this.inner ? { x: 0, y: 0, w: innerWidth, h: innerHeight, free: [0, 0, innerWidth, innerHeight] } : { x: x / k, y: y / k, w: Math.max(2, Math.round(w / k)), h: Math.max(2, Math.round(h / k)), free: [(c[0] - x) / k, (c[1] - y) / k, c[2] / k, c[3] / k].map(Math.round) }, at = JSON.stringify(p);
    if (at === this.told || this.xr?.mode) return; this.told = at; this.place = this.pad.box = p; Object.assign(this.box.style, { left: `${p.x}px`, top: `${p.y}px`, width: `${p.w}px`, height: `${p.h}px` }); if (this.ready) this.frame();
  }
  /** Probki tych samych dzwiekow gra juz sama gra; swiat doklada tylko pomruk i trzask ognia. */
  _hear() {
    const s = this.sound; for (const [k, ...a] of this.plant.havoc.heard.splice(0)) if (k === 'stop') s.hold('ogien', 0); else if (k === 'rumble') s.rumble(...a); else if (k === 'ogien' || k === 'deszcz') s.hold(k, ...a); else if (k === 'para' && !this.xr.mode && !matchMedia('(prefers-reduced-motion: reduce)').matches) this.view.recede();
  }
  _hush() { this.sound.hold('ogien', 0); this.sound.hold('deszcz', 0); this.sound.sleep(!this.on); }
  /** Kamera rusza sie przed klatka gry, zeby podpisy lezaly dokladnie na elementach. */
  look() {}
  _pass(free) {
    for (const e of this.queue.splice(0)) {
      if (e.type === 'wheel') { if (free) this.pad.dispatchEvent(new WheelEvent('wheel', { deltaY: e.deltaY, deltaMode: e.deltaMode, clientX: e.clientX, clientY: e.clientY, ctrlKey: e.ctrlKey, cancelable: true })); continue; }
      if (e.type === 'pointerdown' && (free || this.held.size)) this.held.add(e.pointerId);
      if (!this.held.has(e.pointerId)) continue;
      const o = { pointerId: e.pointerId, pointerType: e.pointerType }; for (const k of KEYS) o[k] = e[k]; this.pad.dispatchEvent(new PointerEvent(e.type, o));
      if (e.type === 'pointerup' || e.type === 'pointercancel') this.held.delete(e.pointerId);
    }
  }
  /** Rzut plaszczyzny rysunku na plotno gry: trzy wiersze po trzy liczby. */
  _lens(to) {
    const { M } = this.plant.c, c = this.camera, { x, y, w, h } = this.wide, r = this.plant.root; r.updateWorldMatrix(true, false); c.updateMatrixWorld();
    const e = new THREE.Matrix4().multiplyMatrices(c.projectionMatrix, c.matrixWorldInverse).multiply(r.matrixWorld).elements, row = k => [e[k], -e[4 + k], e[12 + k] - M.shift * e[k] + M.floor * e[4 + k]], [cx, cy, cw] = [row(0), row(1), row(3)];
    for (let i = 0; i < 3; i++) { to[3 + i] = 0.5 * w * cx[i] + (0.5 * w + x) * cw[i]; to[6 + i] = -0.5 * h * cy[i] + (0.5 * h + y) * cw[i]; to[9 + i] = cw[i]; }
  }

  // ---- Rozmowa z gra -------------------------------------------------------------------------------------------
  /** Swiat stoi, a jego plotno nie czeka wlasnie na powrot karty. */
  get whole() { const r = this.ready && this.keeper.renderer; return !!r && !r.getContext().isContextLost(); }
  ask(said, x, y) {
    said[0] = this.whole ? 2 : this.part; said[2] = this.xr?.mode ? 1 : 0; said[17] = this.whole && this.post.json ? 1 : 0;
    if (this.trouble) { said[0] = this.trouble === 'tap' ? 2 : -1; said[16] = FAULTS[this.trouble]; this.trouble = ''; }
    if (!this.whole || this.xr.mode || !this.on) return;
    const t = performance.now(), dt = Math.min(0.1, Math.max(0, (t - (this.then ?? t)) / 1000)); this.then = t; if (this.inner) { this._lens(said); return; } this.view.tick(dt); this._lens(said);
    const k = this.dpi, h = x > -1e5 ? this.aimAt(x / k, y / k) : null; this.under = h; if (h) this._tell(said, h);
  }
  /** Kolektor CANDU i rura w basenie naleza do reaktora, a zbiornik zrzutowy PWR do obudowy. */
  _id(id) { const M = this.plant.c.M; return id > 1e9 ? (M.find('quench')?.id === id ? M.find('containment') : M.find('vessel') ?? M.find('pool'))?.id ?? null : id; }
  _tell(said, h) { const { M } = this.plant.c, id = this._id(h.target.id); said[12] = id === null ? 2 : 1; said[13] = h.at[0] + M.shift; said[14] = M.floor - h.at[1]; said[15] = id ?? 0; }
  info(t) { return super.info(this.plant.c.M.find('quench')?.id === t.id ? t : { ...t, id: this._id(t.id) }); }
  /** Gra ma nowa chwile: `post` niesie jej stan i to, jak patrzy gracz. */
  show() {
    const m = this.post.meta; if (m[15] > 0.5 !== isEnglish()) setEnglish(m[15] > 0.5); this._place();
    if (!this.on) { this.on = this.fresh = true; this.trouble = ''; clearTimeout(this.gone); this.box.hidden = false; this.sound.sleep(false); this.then = this.last = undefined; this.late = true; }
    if (!this.whole) { this.queue.length = 0; if (!this.trouble) { const again = this.fresh && this.once; this.fresh = false; this.keeper.raise(again); } return; }
    if (m[0] === 2 && !this.xr.mode && !this.entering) this._enter();
    // Na telefonie budowa trwa sekunde albo dwie: gra zdazy najpierw napisac, na co gracz czeka.
    if (this.post.json) { this.wait ??= tier.light ? 3 : 1; if (--this.wait > 0) return; this._build(); }
    const feed = this.plant.model; feed.dt = m[11]; const fresh = feed.born !== m[12]; feed.born = m[12]; const hour = this._hour(); if (hour && this.world.key !== hour) this.world.when(hour);
    if (fresh || this.late) { this.late = false; this.plant.join(); }
    if (m[16] !== this.news0) { if (this.news0 !== undefined && this.xr.mode) for (const a of this.xr.arms) a.buzz(0.7, 90); this.news0 = m[16]; }
    if (this.xr.mode) return; if (this.walks) { const w = this.walks; this.walks = null; this.stroll(w); }
    if (this.inner) { this.queue.length = 0; if (m[14] > 0.5) this.walk?.wyjdz(); } else { this._pass(m[10] > 0.5); this.hover(m[10] > 0.5 && !this.held.size ? this.under : null); }
    // Pod menu swiata nie widac, wiec stoi ostatnia klatka.
    if (m[14] > 0.5) return;
    const t = performance.now(), dt = Math.max(0, (t - (this.last ?? t)) / 1000); this.last = t; this.renderer.info.reset(); this.tick(Math.min(0.1, dt), undefined, dt);
  }
  /** Gracz wrocil do plaskiego rysunku: nic sie nie rysuje i nie gra. Swiat czeka chwile gotowy, a potem oddaje pamiec; telefon oddaje ja od razu, gdy potrzebuje jej gra. */
  rest(press) {
    const was = this.on; if (was) { this.walk?.wyjdz(); this.on = false; this.queue.length = 0; this.held.clear(); this.box.hidden = true; this._hush(); }
    if (!was && !press) return; clearTimeout(this.gone); if (tier.light && (press || !this.ready)) this.keeper.rest(); else this.gone = setTimeout(() => this.keeper.rest(), KEEP());
  }
  order(text) {
    const [what, a, b] = text.split(' '); if (what === 'hour') this.hour = a; if (!this.ready) return;
    if (what === 'cut') this.toggle(a, b === '1'); else if (what === 'all') this.plant.all(a === '1'); else if (what === 'slide') this.setSlide(+a);
    else if (what === 'shot') this.view.go(a); else if (what === 'frame') this.view.frameHall(a === '1', a === 'off' ? null : text.split(' ').slice(2).map(Number)); else if (what === 'leave') this.leave(); else if (what === 'inside') this.inside();
  }
  toggle(k, v) { this.plant.toggle(k, v); }
  /** Lista dla gry, gdy cos sie w niej zmienilo. */
  panes() {
    if (!this.ready) return; const t = JSON.stringify({ cuts: this.cuts().map(k => [k, tr(this.cutName(k)), this.plant.on[k]]), slide: this.slide(), shots: this.view.shots().map(([k, t]) => [k, tr(t)]), shot: this.view.now ?? '', hour: this.world.kind === 'land' ? this.world.key : '', inside: !powod(this), look: STYL });
    if (t === this.key) return; this.key = t; return t;
  }

  // ---- Spacer i nastawnia ----------------------------------------------------------------------------------------
  /** W czasie spaceru swiat zajmuje cale okno i lezy nad interfejsem gry. */
  async inside(to) {
    if (this.xr?.mode && this.walk?.on) { this.walk.rece.tablica(); return; } if (this.inner || !this.whole) return; if (!this.xr.mode) { this.inner = true; this.told = ''; this.held.clear(); this.box.classList.add('spacer'); this._place(); }
    const ok = await super.inside(to); if (!ok) this.walked(false); return ok;
  }
  walked(v) { if (v || !this.inner) return; this.inner = false; this.told = ''; this.box.classList.remove('spacer'); if (this.on) this._place(); document.querySelector('canvas')?.focus({ preventScroll: true }); }
  /** Guziki nastawni nie ruszaja modelu, tylko prosza gre: ona naciska swoj wlasny przycisk, wiec lekcje, zlecenia i dyzury blokuja je tak samo. */
  wish(text) { if (this.post.wishes.length < 8) this.post.wishes.push(text); }
  scram() { this.wish('scram'); }
  setPower(v) { this.wish(`power ${(0.05 + 0.95 * v).toFixed(4)}`); }
  setPace(v) { this.wish(`pace ${v}`); }
  again() { this.wish('again'); }
  fault(key) { this.wish(`fault ${key}`); }
  /** Gra mowi, co te guziki maja teraz pokazac. */
  heard() { this.ctl = null; const { pace, news } = JSON.parse(this.post.desk); if (pace !== undefined) this.pace = this.plant.pace = pace; if (news !== this.said) { this.said = news; if (news && this.walk?.on) this.walk.hud.uwaga(news, true); } }

  // ---- Gogle -----------------------------------------------------------------------------------------------------
  /** Przegladarka nie rysuje strony, gdy gracz ma gogle, wiec to one daja klatki takze grze. */
  async _enter() {
    this.entering = true;
    try {
      const r = this.renderer; await this.xr.enter('vr'); let last = performance.now();
      r.setAnimationLoop((t, frame) => { const dt = Math.max(0, (t - last) / 1000); last = t; this.panel.beat(); if (!this.ready || !this.xr.mode) return; r.info.reset(); this.tick(Math.min(0.1, dt), frame, dt); });
    // Przegladarka wpuszcza do gogli tylko zaraz po nacisnieciu, a pierwsze wczytanie trwa dluzej.
    } catch (e) { console.warn(e); this.xr.mode = null; this.trouble = 'tap'; this._revive(); } finally { this.entering = false; }
  }
  left() { super.left(); this.renderer.setAnimationLoop(null); this.told = ''; this.late = true; this.panel.rest(); this._revive(); }
  /** Gra znow rysuje sie w rytmie strony. Prosba idzie osobno, bo koniec sesji moze przyjsc w srodku jej klatki. */
  _revive() { setTimeout(() => this.post.game?.pulse(0, 0, 0), 0); }
}
