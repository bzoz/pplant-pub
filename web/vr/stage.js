// Swiat 3D bez strony wokol niego: elektrownia, kamera, gogle i dzwieki. Uzywa go strona widoku (`main.js`) i sama gra (`live.js`).
import * as THREE from 'three';
import { makeDetail, prepare, shared, base, brew } from './look.js';
import { makeNoise } from './fluid.js';
import { Plant, CUTS } from './plant.js';
import { World, sheets } from './world.js';
import { tier, log } from './tier.js';
import { settled, stats } from './forge.js';
import { first } from './climb.js';
import { Panel, Card } from './panel.js';
import { targets, pick } from './pick.js';
import { Xr } from './xr.js';
import { Camera } from './camera.js';
import { Sound } from './sound.js';
import { tr } from './words.js';
import { rysuj } from './styl.js';
import { Sito } from './sito.js';

const query = new URLSearchParams(location.search), V = (...a) => new THREE.Vector3(...a);
const LABEL = { walls: 'Ściany budynków', containment: 'Obudowa bezpieczeństwa', vessel: 'Zbiornik reaktora', gear: 'Urządzenia', pipes: 'Rury' };

/** Dlaczego na tym urzadzeniu nie ma spaceru; `null`, gdy jest. */
export function powod(app) {
  const kind = app.plant.layout?.fuel; if (kind === 'magic') return 'Czajnik nie ma pomieszczeń, do których da się wejść.'; if (kind === 'rocket') return 'Silnik rakiety nie ma pomieszczeń, do których da się wejść.';
  if (tier.level >= 2 && !tier.phone) return 'Karta graficzna jest za słaba na wnętrza w skali 1:1.'; if (tier.phone && !(navigator.deviceMemory >= 6)) return 'Ten telefon ma za mało pamięci na wnętrza w skali 1:1.'; return null;
}

export class Stage {
  /** `pad` przyjmuje mysz i palce. Na stronie jest nim plotno, a w grze jej wlasny interfejs, ktory lezy nad swiatem. */
  constructor(pad) {
    this.scene = new THREE.Scene(); this.camera = new THREE.PerspectiveCamera(38, 1, 0.02, 160);
    this.panel = this.desk(); this.card = new Card(); this.scene.add(this.panel.mesh, this.card.mesh, this.card.line);
    this.pace = 1; this.tab = 'cuts'; this.at = 0; this.mine = []; this.own = false; this.hall = false; this.focus = null; this.spot = null; this.touching = true;
    this.extras = new THREE.Group();
    this._blade(); this._marks();
    this.view = new Camera(this, pad); this.orbit = this.view.orbit; this.sound = new Sound();
  }
  /** Swiat i elektrownia na nowym plotnie. Po utracie obrazu powstaja od poczatku, a model, przekroje, pora dnia i ujecie zostaja. */
  stage(renderer) {
    const p = this.plant, w = this.world, was = this.was; this.walk?.porzuc(); this.renderer = renderer; this.sharp = null; for (const o of [p?.root, this.xr?.scene]) if (o) this._drop(o);
    this.world = new World(renderer); this.plant = new Plant(renderer); if (tier.sito) this.plant.sito = new Sito(this); this.plant.settle(this.world); this.plant.root.add(this.world.root, this.extras); this.scene.add(this.plant.root); this.xr = new Xr(this); base.rich = true;
    if (!p) return; const { model, on, t, plane, now, pace } = p; p.model = null; this.world.key = w.key; Object.assign(this.plant, { on, t, plane, now, pace }); if (!model) return; this.was = null; this._set(model); this.was = was; this._page();
  }
  _drop(root) { this.scene.remove(root); root.remove(this.extras); for (const r of [root, this.extras]) r.traverse(o => { o.geometry?.dispose(); if (o.material?.dispose) { o.material.map?.dispose(); o.material.dispose(); } }); }
  /** Pierwszy obraz powstaje po kawalku i za kazdym razem czeka na karte: telefon, ktory dostalby wszystkie shadery i cale swiatlo naraz, zgubilby obraz. */
  async wake(tick) {
    if (tier.phone) return first(this, tick);
    const r = this.renderer, gl = r.getContext(), l = [], draw = () => { r.info.reset(); r.render(this.scene, this.camera); }, wait = async () => { if (!await settled(gl)) throw new Error('obraz zgubiony przy rysowaniu'); };
    this.plant.tick(0, 0); this.plant.aim(); const back = this.plant.havoc.rig(); this.scene.traverseVisible(o => { if (o.isMesh || o.isLine || o.isPoints) l.push(o); }); await brew(r, l, this.camera, this.scene, tier.light ? [false] : [false, true]); await wait(); for (const o of l) o.visible = false;
    try { for (let k = 0; k < l.length; k++) { l[k].visible = true; draw(); l[k].visible = false; await wait(); tick?.(k / l.length); } } finally { for (const o of l) o.visible = true; back(); }
    while (this.plant.light.todo) { this.plant.light.run(tier.burst); await wait(); } this.plant.warm(draw); await wait(); this._check();
  }
  /** Zle skompilowany shader nie rysuje nic i nikt o tym nie mowi, wiec trafia do listy klopotow. */
  _check() { const gl = this.renderer.getContext(); for (const p of this.renderer.info.programs) if (!gl.getProgramParameter(p.program, gl.LINK_STATUS) && !gl.isContextLost()) { const s = `shader ${p.name || p.type}: ${(gl.getProgramInfoLog(p.program) || gl.getShaderInfoLog(p.vertexShader) || gl.getShaderInfoLog(p.fragmentShader) || '').trim()}`; log(s); console.error(s); } }

  /** Panel w goglach. */
  desk() { return new Panel(this); }
  title() { return this.name ?? ''; }
  // ---- Elektrownia ---------------------------------------------------------------------------------------------
  _set(model) {
    this.walk?.wyjdz();
    // Noc z Czarnobyla i odjazd kamery nie przechodza na nastepna elektrownie.
    if (this.was) { this.world.when(this.was); this.was = null; } this.plant.gale = 0; this.view.pull = null;
    const root = this.plant.root; root.remove(this.extras);
    this.plant.set(model); root.add(this.extras); this.ctl = null; if (!this.tabs().includes(this.tab)) this.tab = 'cuts';
    const c = this.plant.c, b = c.base; this.list = targets(c); this.focus = this.spot = null; this.card.hide(); this.near = null;
    this.tableSize = [(b.x1 - b.x0 + 2 * b.edge) * this.plant.fit + 0.07, (b.z1 - b.z0 + 2 * b.edge) * this.plant.fit + 0.07]; this.middle = V((b.x0 + b.x1) / 2, 0, (b.z0 + b.z1) / 2);
    this._plaque(); this.reset(true); this.frame(); this._mark(null);
  }
  /** Z `?pomiar` w adresie panel pokazuje, jak szybko rysuje sie obraz. */
  measure() { return query.has('pomiar') && this.load ? `${Math.round(this.rate)} ${tr('kl/s')}, ${this.load.calls} / ${Math.round(this.load.triangles / 1000)}k` : ''; }
  setPace(v) { this.pace = this.plant.pace = v; this._page(); }
  // ---- Sterowanie ------------------------------------------------------------------------------------------------
  /** Stan zakladki sterowania prosto z modelu. */
  control() { return this.ctl ??= JSON.parse(this.plant.model.panel()); }
  _do(f) { f(this.plant.model); this.ctl = null; this._page(); }
  tabs() { const c = this.control(); return c.drives || c.faults.length ? ['cuts', 'control'] : ['cuts']; }
  setTab(k) { this.tab = k; this.ctl = null; this._page(); }
  scram() { this._do(m => m.scram()); if (!this.pace) this.setPace(1); }
  setPower(v) { this._do(m => m.power(0.05 + 0.95 * v)); }
  /** Awaria sama wybiera tempo, przy ktorym warto na nia patrzec. */
  fault(key) { if ((key === 'night' || key === 'island') && this.world.kind === 'land') { this.was ??= this.world.key; this.world.when('night'); } if (key === 'island') this.plant.gale = 1; this._do(m => { this.pace = this.plant.pace = m.act(key); }); }
  again() { this.plant.gale = 0; this.view.back(); if (this.was) { this.world.when(this.was); this.was = null; } this.plant.again(); this.ctl = null; this.setPace(1); }
  clock() { const { going } = this.plant; return `${tr('Czas')} ${this.control().clock}${going < this.pace ? `, ${tr('teraz')} ${Math.round(going)}×` : ''}`; }
  /** Podpowiedz, gdy awaria czeka na ruch gracza. */
  hint() { const c = this.control(), S = this.plant.S; return c.faults.some(f => f.key === 'night') && (S[19] > 0.02 || S[34] > 0.5) ? tr('Moc wymknęła się spod kontroli i para zerwała pokrywę reaktora. „Od nowa” stawia elektrownię od początku.') : c.faults.some(f => f.key === 'night' && f.on) && !c.scram ? tr('Mała moc i zatruty rdzeń. Teraz naciśnij SCRAM.') : c.spent ? tr('Z tego nie da się już wyjść. „Od nowa” stawia elektrownię od początku.') : ''; }
  cuts() { const M = this.plant.c?.M; return CUTS.filter(k => M && (k !== 'containment' || M.find('containment')) && (k !== 'walls' || M.hull || this.plant.c.houses.length)); }
  cutName(k) { const M = this.plant.c?.M; return k === 'walls' && M?.hull ? 'Kadłub' : k === 'vessel' && M?.engine ? 'Silnik i zbiornik' : k === 'vessel' && this.plant.c?.body ? 'Blok reaktora' : LABEL[k]; }
  toggle(k) { this.plant.toggle(k); this._page(); }
  all(v) { this.plant.all(v); this._page(); }
  /** Suwak ciecia: srodek to os elektrowni, prawy koniec to przod makiety. */
  slide() { return Math.min(1, Math.max(0, 0.5 + this.plant.plane / (2 * this.plant.reach))); }
  setSlide(v) { this.setPlane(Math.abs(v - 0.5) < 0.025 ? 0 : (v - 0.5) * 2 * this.plant.reach); }
  setPlane(z) { const r = this.plant.reach * 0.98; this.plant.plane = Math.abs(z) < 5 ? 0 : Math.max(-r, Math.min(r, z)); this.shown = 1.6; this._page(); }

  // ---- Polozenie -----------------------------------------------------------------------------------------------
  /** Miejsce na poczatek: na ekranie i na stole srodek elektrowni w zerze, a w goglach prawdziwa wielkosc i widok ze wzniesienia przed plotem. */
  home() {
    const { fit, c, size, layout } = this.plant, ar = this.xr.mode === 'ar'; if (this.xr.mode !== 'vr') return { p: V(0, ar ? (this.level ?? 0.72) - c.base.bottom * fit : 0, 0), k: fit };
    const k = 1 / layout.unit, n = c.site?.knoll; if (!n) return { p: V(0, 1.35 - size.y * k * 0.42, this.stand() - Math.max(2.5, size.x * k * 0.62)).addScaledVector(this.middle, k), k };
    // Gracz stoi z boku bramy, wiec swiat obraca sie wokol niego tak, zeby srodek elektrowni byl na wprost.
    const yaw = Math.atan2(this.middle.x * k - n.x, n.z - this.middle.z * k); return { p: V(-n.x, -n.h, -n.z).applyAxisAngle(V(0, 1, 0), yaw).add(V(0, 0, this.stand())).addScaledVector(this.middle, k), k, yaw };
  }
  reset(now) {
    const r = this.plant.root, h = this.home(); h.p.addScaledVector(this.middle, -h.k); if (this.anchor && this.xr.mode === 'ar') h.p.x += this.anchor.x, h.p.z += this.anchor.z; if (now === true || !this.xr.mode) r.rotation.set(0, h.yaw ?? 0, 0);
    if (now === true) { r.position.copy(h.p); r.scale.setScalar(h.k); this.moved(); } else { this.xr.want = { p: h.p, yaw: h.yaw ?? 0, k: h.k }; if (!this.xr.mode) { r.position.copy(h.p); r.scale.setScalar(h.k); } this.setPlane(0); if (!this.xr.mode) this.frame(); }
  }
  limits() { return [this.plant.fit * 0.25, 1 / this.plant.layout.unit]; }
  turn(a, k) { const r = this.plant.root, [lo, hi] = this.limits(); r.rotation.y += a; r.scale.setScalar(Math.min(hi, Math.max(lo, r.scale.x * k))); this.moved(); }
  /** W goglach zasieg kamery idzie za wielkoscia swiata, zeby horyzont byl widoczny, a bliskie rzeczy nie migotaly. */
  moved() { if (!this.xr.mode) return; const c = this.camera, m = this.plant.root.scale.x * (this.plant.layout?.unit ?? 20), near = Math.min(0.1, Math.max(0.02, m * 0.8)), far = Math.max(30, 14000 * m); if (Math.abs(c.near / near - 1) > 0.05 || Math.abs(c.far / far - 1) > 0.05) { c.near = near; c.far = far; c.updateProjectionMatrix(); } }
  /** Pora dnia: 'day', 'dusk' albo 'night'. */
  setTime(key) { this.world.when(key); this._page(); }
  stand() { return this.tableSize[1] / 2 + 0.70; }
  put(p, eye) { const r = this.plant.root, k = this.plant.fit * 0.75, yaw = Math.atan2(eye.x - p.x, eye.z - p.z); this.level = p.y; this.anchor = p.clone(); this.xr.want = { p: this.middle.clone().multiplyScalar(-k).applyAxisAngle(V(0, 1, 0), yaw).add(V(p.x, p.y - this.plant.c.base.bottom * k, p.z)), yaw, k }; this.placing = false; this.panel.draw(); r.visible = true; }
  place() { this.placing = !!this.xr.eyes; this.panel.draw(); }
  leave() { this.renderer.xr.getSession()?.end(); }
  entered(mode) { base.rich = false; document.body.classList.add('gogle'); this.panel.mesh.visible = true; this.plant.spare = 6; this.focus = null; this.card.hide(); this.plant.outside(mode !== 'ar'); this.world.few(true); this.plate.visible = mode === 'ar'; if (mode === 'ar') { this.scene.background = null; this.placing ??= false; } else this.placing = undefined; this.reset(true); this.panel.draw(true); this.knob.visible = true; }
  left() { base.rich = true; document.body.classList.remove('gogle'); this.plant.outside(true); this.world.few(false); this.plate.visible = false; this.panel.mesh.visible = false; this.plant.spare = 7; this.card.hide(); this.knob.visible = false; this.placing = undefined; this.anchor = null; this.level = undefined; this._mark(null); this.reset(true); this.view.now = 'whole'; this.frame(); }
  /** Panel staje z lewej przed graczem, na wyciagniecie reki. */
  summon(eye, arm) {
    const cam = this.renderer.xr.getCamera(), d = V(0, 0, -1).transformDirection(cam.matrixWorld); d.y = 0; if (d.length() < 0.1) d.set(0, 0, -1); d.normalize();
    // Tablet jest wiekszy i wazniejszy niz panel z przyciskami, wiec stoi blizej srodka i nizej, pod widokiem na reaktor.
    const [side, low] = this.panel.point ? [0.62, 0.36] : [0.86, 0.30], a = arm ? -0.12 : side, p = d.clone().applyAxisAngle(V(0, 1, 0), a).multiplyScalar(arm ? 0.5 : 0.62).add(eye); p.y = eye.y - (arm ? 0.24 : low);
    const m = this.panel.mesh; m.position.copy(p); m.lookAt(eye.x, eye.y - 0.05, eye.z); m.updateMatrixWorld(); m.visible = true; this.carried = false; this.glide = null;
  }
  follow(eye, dt) { const m = this.panel.mesh; if (this.carried || !m.visible) return; if (m.position.distanceTo(eye) > 1.9) this.summon(eye, null); }

  // ---- Spacer po wnetrzu (`walk.js`): wczytuje sie dopiero przy wejsciu ------------------------------------------
  async inside(to) {
    // W przyspieszonym czasie pol dyzuru minelaby, zanim gracz obejdzie jedna hale. Zwalnia od razu, bo samo wczytywanie tez trwa.
    const pedzi = !this.walk?.on && (this.control().pace ?? this.pace) > 1 && !powod(this); if (pedzi) this.setPace(1); const { Spacer } = await import('./walk.js'), ok = await (this.walk ??= new Spacer(this)).wejdz(to);
    if (ok && pedzi) this.walk.hud.uwaga(tr('Czas zwolnił do 1×, żeby nic cię tu nie ominęło. Tempo zmienisz na pulpicie w nastawni.'), true); return ok;
  }

  // ---- Zmiana wygladu (`wybor.js`) --------------------------------------------------------------------------------
  /** Jak gracz teraz patrzy. Same liczby i napisy, bo strona odklada to na czas swojego ponownego wczytania. */
  gaze() {
    const { on, plane, gale = 0 } = this.plant, w = this.walk?.on ? this.walk : null;
    return { on: { ...on }, plane, gale, tab: this.tab, hour: this.world.key, was: this.was ?? null, eye: this.view.save(), walk: w && { tu: w.tu, p: w.zapis(), yaw: w.yaw, pitch: w.pitch } };
  }
  /** Ta sama elektrownia w drugim wygladzie: te same przekroje, pora dnia i kamera, od razu, bez przejsc. */
  regard(o) {
    const p = this.plant; Object.assign(p.on, o.on); for (const k of CUTS) p.t[k] = p.on[k] ? 1 : 0; p.plane = p.now = o.plane; p.gale = o.gale; p._cut(); p.relight(); this.tab = this.tabs().includes(o.tab) ? o.tab : 'cuts';
    this.world.when(o.hour, true); this.was = o.was; this.view.load(o.eye); this._page();
  }
  /** Gracz wraca dokladnie tam, gdzie stal; ruina wpuszcza go tylko przed brame. */
  async stroll({ tu, p, yaw, pitch }) { if (!await this.inside([tu, 'wejscie'])) return; const w = this.walk; if (tu !== 'teren' && w.wrak()) return; await w.skocz(tu, 'wejscie', true); w.postaw(p); w.yaw = yaw; w.pitch = pitch; w.nad = null; }

  // ---- Noz przekroju i ramka zaznaczenia -------------------------------------------------------------------------
  _blade() {
    const line = new THREE.LineBasicMaterial({ color: 0xffd23f, transparent: true, opacity: 0.8, depthWrite: false, toneMapped: false });
    this.blade = new THREE.LineLoop(new THREE.BufferGeometry().setFromPoints([V(0, 0), V(1, 0), V(1, 1), V(0, 1)]), line); this.blade.frustumCulled = false; this.blade.visible = false;
    this.knob = new THREE.Mesh(new THREE.TorusGeometry(1, 0.3, 12, 32), new THREE.MeshBasicMaterial({ color: 0xffd23f, toneMapped: false })); this.knob.rotation.y = Math.PI / 2; this.knob.visible = false; this.shown = 0;
    this.extras.add(this.blade, this.knob);
  }
  _bladeTick(dt) {
    const c = this.plant.c, b = c.base, z = this.plant.now; this.shown = Math.max(0, this.shown - dt); const s = this.plant.root.scale.x;
    // Przy elektrowni prawdziwej wielkosci galka bylaby daleko za plotem: zostaje suwak na panelu.
    this.knob.visible = !!this.xr.mode && this.plant.size.x * s < 8;
    this.blade.visible = this.shown > 0 || !!this.knob.userData.hot; this.blade.position.set(b.x0 - 8, 2, z); this.blade.scale.set(b.x1 - b.x0 + 16, c.box.max.y - 20, 1); this.blade.material.opacity = Math.min(1, this.shown * 1.5 + (this.knob.userData.hot ? 1 : 0)) * 0.85;
    const r = 0.017 / s * Math.min(3, Math.max(1, s / this.plant.fit * 0.6)); this.knob.scale.setScalar(this.knob.userData.hot ? r * 1.25 : r); this.knob.position.set(b.x1 + b.edge + 12 + r, 6, z);
  }
  knobAt() { return this.knob.getWorldPosition(V()); }
  knobHot(v) { this.knob.userData.hot = v; this.knob.material.color.set(v ? 0xffffff : 0xffd23f); }
  _marks() {
    this.brackets = new THREE.LineSegments(new THREE.BufferGeometry(), new THREE.LineBasicMaterial({ color: 0xffd23f, transparent: true, depthTest: false, toneMapped: false })); this.brackets.frustumCulled = false; this.brackets.renderOrder = 19; this.brackets.visible = false; this.extras.add(this.brackets);
  }
  /** Rogi ramki wokol elementu albo linia wzdluz rury. */
  _mark(t) {
    const m = this.brackets; if (t === this.marked) return; this.marked = t; m.visible = !!t; if (!t) return; const p = [];
    if (t.pipe) { const w = this.plant.c.ribbons.find(r => r.id === t.pipe.id).way.p; for (let k = 0; k + 1 < w.length; k++) p.push(...w[k], ...w[k + 1]); }
    else { const { lo, hi } = t; for (let c = 0; c < 8; c++) { const q = [0, 1, 2].map(k => c >> k & 1 ? hi[k] + 3 : lo[k] - 3); for (let k = 0; k < 3; k++) { const e = [...q], l = Math.min(34, (hi[k] - lo[k]) * 0.28); e[k] += c >> k & 1 ? -l : l; p.push(...q, ...e); } } }
    m.geometry.dispose(); m.geometry = new THREE.BufferGeometry(); m.geometry.setAttribute('position', new THREE.Float32BufferAttribute(p, 3));
  }
  info(t) { if (t.id === null) return { name: tr(t.name), about: tr(t.about ?? 'Zdejmij ściany przełącznikiem, żeby zajrzeć do środka.'), rows: t.rows === undefined ? [] : JSON.parse(this.plant.model.info(t.rows) ?? '{}').rows ?? [] }; const s = this.plant.model.info(t.id); return s ? JSON.parse(s) : { name: this.plant.layout.items.find(i => i.id === t.id)?.name ?? '', rows: [] }; }
  hover(h) { this.spot = h; if (!this.focus) this._mark(h?.target ?? null); }
  select(h) { this.focus = h && h.target !== this.focus?.target ? h : null; this._mark(this.focus?.target ?? null); this.fresh = 0; if (!this.focus) this.card.hide(); this._page(); }

  // ---- Ekran ---------------------------------------------------------------------------------------------------
  /** Gdzie na stronie lezy obraz (x, y, w, h) i ktora jego czesc `free` jest widoczna. */
  room() { return { x: 0, y: 0, w: innerWidth, h: innerHeight, free: [0, 0, innerWidth, innerHeight] }; }
  /** Rozmiar obrazu i jego czesc, ktorej nie zaslania panel. Wybrane ujecie ustawia sie w niej od nowa; po zmianie samego panelu tylko wtedy, gdy ta czesc jest inna. */
  frame(fresh = true) {
    if (this.xr.mode || !this.plant.layout) return;
    const q = this.room(), at = JSON.stringify(q); if (!fresh && at === this.free) return; this.free = at; this.field = q; this._size();
    this.view.resize(q); if (this.view.now) this.view.go(this.view.now, true);
  }
  _size() { this.renderer.setPixelRatio(Math.min(devicePixelRatio, tier.ratio) * (this.sharp?.k ?? 1)); this.renderer.setSize(this.field.w, this.field.h, false); }
  /** Gdy karta nie nadaza, obraz liczy sie w mniejszej rozdzielczosci, a potem probuje wrocic, za kazdym razem rzadziej. */
  _suit(dt) {
    if (this.fixed || this.xr.mode || document.hidden) return; const q = this.sharp ??= { k: 1, n: tier.light ? -40 : -150, sum: 0, was: 0, wait: 3, left: 3 }; if (dt > (tier.light ? 0.3 : 0.08) || ++q.n <= 0) return; q.sum += dt; const wild = this.plant.havoc.puffs.n > 400; if (q.n < (wild ? 16 : 50)) return;
    const ms = q.sum / q.n * 1000, k = q.k, step = [1, 0.85, 0.72, 0.6], i = step.indexOf(k); q.n = q.sum = 0;
    // Zmniejszenie, ktore nic nie dalo, znaczy, ze to nie karta jest waskim gardlem. W czasie wybuchu obraz sam robi sie ciezszy, wiec to nic nie mowi.
    if (wild) q.was = q.off = 0;
    if (q.was && ms > q.was * 0.94) { q.k = step[Math.max(0, i - 1)]; q.was = 0; q.off = 40; }
    else if (q.off > 0) { q.off--; q.was = 0; }
    else if (ms > 21 && i < step.length - 1) { if (q.rose) q.wait = Math.min(80, q.wait * 3); q.k = step[i + 1]; q.was = ms; q.left = q.wait; q.rose = false; }
    else { q.was = 0; q.rose = false; if (ms < 18 && i > 0 && --q.left <= 0) { q.k = step[i - 1]; q.left = q.wait; q.rose = true; } }
    if (q.k !== k) this._size();
  }
  ray(x, y) { const q = this.field, n = V((x - q.x) / q.w * 2 - 1, 1 - (y - q.y) / q.h * 2, 0.5).unproject(this.camera), o = this.camera.position.clone(); return [o, n.sub(o).normalize()]; }
  aimAt(x, y) { const [o, d] = this.ray(x, y), inv = this.plant.root.matrixWorld.clone().invert(); return pick(this.list, o.applyMatrix4(inv).toArray(), d.transformDirection(inv).toArray()); }
  _page() { if (!this.plant.layout) return; this.page?.(); if (this.xr?.mode) this.panel.draw(); }

  /** Tabliczka z nazwa na przedniej krawedzi podstawy. */
  _plaque() {
    const q = this.plant.c.plaque; this.plate ??= (() => { const c = document.createElement('canvas'); c.width = 1024; c.height = 64; const t = new THREE.CanvasTexture(c); t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 4; const m = new THREE.Mesh(new THREE.PlaneGeometry(1, 1), new THREE.MeshBasicMaterial({ map: t })); m.userData.c = c; this.extras.add(m); return m; })();
    const c = this.plate.userData.c, g = c.getContext('2d'); const l = g.createLinearGradient(0, 0, 1024, 64); l.addColorStop(0, '#b08a45'); l.addColorStop(0.45, '#e2c37c'); l.addColorStop(1, '#a37c3a'); g.fillStyle = l; g.fillRect(0, 0, 1024, 64); g.strokeStyle = '#6b4e1f'; g.lineWidth = 3; g.strokeRect(5, 5, 1014, 54);
    g.fillStyle = '#3a2810'; g.font = '600 36px Barlow, sans-serif'; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(this.title(), 512, 34, 960); this.plate.material.map.needsUpdate = true; this.plate.position.set(q.x, q.y, q.z + 0.8); this.plate.scale.set(q.w, q.h, 1); this.plate.visible = this.xr.mode === 'ar';
  }

  /** Dzwieki awarii, a na ekranie lekki wstrzas i powolny odjazd kamery, dopoki gracz sam nie ruszy widokiem. W goglach kamera stoi. */
  _hear() {
    const s = this.sound; for (const [k, ...a] of this.plant.havoc.heard.splice(0)) if (k === 'stop') { for (const n in s.loops) s.hold(n, 0); } else if (k === 'rumble') s.rumble(...a); else if (k === 'ogien' || k === 'deszcz') s.hold(k, ...a); else { if (k === 'para' && !this.xr.mode && !matchMedia('(prefers-reduced-motion: reduce)').matches) this.view.recede(); s.play(k, ...a); }
  }
  _shake() {
    const a = this.plant.havoc.shake; if (a < 0.02 || matchMedia('(prefers-reduced-motion: reduce)').matches) return; const t = shared.uTime.value, k = 0.0046 * Math.min(1.6, a); this.camera.rotateX(k * Math.sin(t * 47) * Math.cos(t * 13)); this.camera.rotateY(k * 0.7 * Math.sin(t * 41 + 1)); this.camera.rotateZ(k * 0.8 * Math.sin(t * 33 + 2));
  }

  look(dt) { this.view.tick(dt); }
  tick(dt, frame, whole = dt) {
    this.rate = (this.rate ?? 72) + (1 / Math.max(whole, 1e-3) - (this.rate ?? 72)) * 0.03;
    if (this.world.key !== this.paged) { this.paged = this.world.key; this._page(); } // Zaznaczony przycisk pory dnia ma sie zgadzac z niebem, ktokolwiek ja zmienil.
    this._suit(whole); if (this.walk?.on) return this.walk.tick(dt, frame, whole); this.plant.step(dt); this.plant.tick(dt, this.xr.mode ? 1 : 3); this._bladeTick(dt);
    this._hear(); if (this.xr.mode) this.xr.update(dt, frame); else { this.look(dt); this._shake(); }
    this.plant.aim();
    this.fresh = (this.fresh ?? 0) - dt;
    if (this.fresh <= 0) { this.fresh = 0.35; this.ctl = null; if (this.focus) { this.detail = this.info(this.focus.target); if (this.xr.mode) this.card.show(this.detail); } this.news?.(); if (this.xr.mode && (this.tab === 'control' || query.has('pomiar'))) this.panel.draw(); }
    if (this.focus && this.xr.mode) this.card.place(V(...this.focus.at).applyMatrix4(this.plant.root.matrixWorld), V().setFromMatrixPosition(this.renderer.xr.getCamera().matrixWorld), V(0, this.plant.c.box.max.y, 0).applyMatrix4(this.plant.root.matrixWorld).y);
    if (this.plant.cold) this.plant.warm(() => rysuj(this.renderer, this.scene, this.camera));
    rysuj(this.renderer, this.scene, this.camera); this.load = { calls: this.renderer.info.render.calls, triangles: this.renderer.info.render.triangles };
  }
  /** Karta zniknela na chwile, na przyklad gdy przegladarka przenosi obraz na te, do ktorej sa podlaczone gogle: to samo plotno dostaje obrazy od nowa. */
  mend() {
    const r = this.renderer; stats.gauge?.forget(); r.setClearColor(0x000000, this.xr.mode === 'ar' ? 0 : 1); const other = prepare(r); makeDetail(r, sheets()); makeNoise(r); if (other) this._set(this.plant.give()); else this.plant.relight(); this.walk?.odnow();
  }
}
