// Spacer: gracz wchodzi do srodka i chodzi w skali 1:1. Sale sa osobnymi brylami (`wnetrza/`), polaczonymi drzwiami; naraz rysuje sie ta, w ktorej
// stoi gracz, i sasiednia, gdy drzwi sa otwarte. Na zewnatrz stoi ta sama elektrownia, co zawsze. Wszystko wczytuje sie dopiero przy wejsciu.
import * as THREE from 'three';
import { tr, isEnglish } from './words.js';
import { tier } from './tier.js';
import { powod } from './stage.js';
import { shared, brew } from './look.js';
import { K, klatka } from './styl.js';
import { faktury, stan, material, ukos, odmiany, zawczasu } from './wnetrza/wyglad.js';
import { Pokoj } from './wnetrza/pokoj.js';
import { Lampy } from './wnetrza/zywe.js';
import { plan, start, strona, miejsca as spisMiejsc } from './wnetrza/plan.js';
import { Forma } from './wnetrza/forma.js';
import { B } from './wnetrza/czesci.js';
import { Obcy } from './wnetrza/obcy.js';
import { Teren } from './wnetrza/teren.js';
import { Model } from './wnetrza/model.js';
import { zgodna } from './zgodnie.js';
import { Hud } from './wnetrza/hud.js';
import { Rece } from './wnetrza/rece.js';
import { Szum } from './wnetrza/szum.js';
import { Skutki } from './wnetrza/skutki.js';
import { Okno } from './wnetrza/okno.js';
import { Wstrzas } from './wnetrza/wstrzas.js';
import { beat } from './havoc.js';
import { swiat } from './wnetrza/wglad.js';
import './wnetrza/slowa.js';

const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), UP = V(0, 1, 0), PI = Math.PI, clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const OKO = 1.68, R = 0.27, KROK = 0.42, GRUBOSC = 0.3, REKA = 1.7, IDZ = 1.9, BIEG = 4.4;
const dzien = { day: [1, 1, 1], dusk: [0.42, 0.26, 0.2], night: [0.012, 0.016, 0.03] };
// Oko w sali przywyka do jej lamp, a nie do ciemnosci za oknem: jasnosc obrazu jest tu stala, a rosnie dopiero wtedy, gdy noca zgasna lampy.
const OBRAZ = 0.86;
// Noca w halach reaktora i basenu pali sie mniej wiecej co druga lampa, a tam, gdzie ludzie pracuja cala dobe (nastawnia, maszynownia), swiatlo tylko lekko przygasa.
const HALE = new Set(['reaktor', 'basen']), LAMPY = { day: [1, 1], dusk: [0.8, 0.95], night: [0.54, 0.8] };

export class Spacer {
  constructor(app) {
    this.app = app; this.on = false; this.sale = new Map(); this.scena = new THREE.Scene(); this.swiat = new THREE.Group(); this.scena.add(this.swiat); this.kamera = new THREE.PerspectiveCamera(66, 1, 0.06, 260); this.kamera.rotation.order = 'YXZ';
    this.p = V(); this.pochyl = V(); this.nad = null; this.yaw = 0; this.pitch = 0; this.v = V(); this.klatka = 0; this.lampy = new Lampy(); this.klawisze = new Set(); this.drzwi = new Map(); this.opcje = { winieta: true, plynnie: true, obrot: true, ...JSON.parse(localStorage.getItem('elektrownia-spacer') ?? '{}') };
    this.hud = new Hud(this); this.rece = new Rece(this); this.szum = new Szum(this); this.teren = this.ziemia = new Teren(this); this.skutki = new Skutki(this); this.okno = new Okno(this); this.wstrzas = new Wstrzas(this);
  }
  get vr() { return !!this.app.xr?.mode; }
  get renderer() { return this.app.renderer; }
  /** Dane elektrowni, od ktorych zaleza sale i skale zegarow. */
  _dane() {
    const { S, layout } = this.app.plant, k = layout.fuel, load = S[1], znam = { rbmk: 1000, pwr: 1000, bwr: 1200, heavy: 690, pebble: 92, sub: 45, test: 1, pool: 0 }[k] ?? 500, moc = load > 0.3 && S[3] > 0.5 ? S[3] / Math.min(1.05, load) : znam;
    return { kind: k, moc, turbina: layout.items.some(i => i.kind === 'turbine'), strona: strona(layout), cisnienie: Math.max(S[4], { rbmk: 68, bwr: 70, pwr: 153, heavy: 98, pebble: 70, pool: 1.5, test: 1.5 }[k] ?? 70), tablica: () => [`P ${Math.round(moc)} MW   cos φ ${tr('0,9')}`, `U ${moc > 600 ? 24 : 11} kV   f 50 Hz`, `n 3000 ${tr('obr/min')}`, tr('chłodzenie wodorem i wodą')] };
  }
  // ---- Wejscie i wyjscie -----------------------------------------------------------------------------------------
  /** Wchodzi do sali `cel` ([sala, miejsce]); pierwsze wejscie wczytuje wnetrza. `postep` dostaje 0..1. */
  async wejdz(cel = null) {
    if (this.wchodzi) return; const p = powod(this.app); if (p) { this.hud.uwaga(tr(p)); return false; } this.wchodzi = true;
    try {
      this.hud.zaslona(tr('Otwieram elektrownię…'), 0); const L = this.app.plant.layout, id = `${L.name}|${L.fuel}|${zgodna(L)}`; if (this.id !== id || this.dla !== this.renderer) { this._wyrzuc(); this.id = id; this.dla = this.renderer; }
      this.dane ??= this._dane(); this.jezyk ??= isEnglish(); if (zgodna(L)) await this.app.plant.gotujPomosty(); this._teren(); const po = this.teren.model; if (po) await this._zagotuj(this.app.scene); this.plan ??= (p => po ? this.teren.plan(p) : p)(plan(this.dane.kind, this.dane.moc, this.dane.turbina, this.dane.strona)); cel ??= po ? this.teren.start : start(this.plan); if (!this.plan[cel[0]] && cel[0] !== 'teren') cel = [Object.keys(this.plan)[0], 'wejscie'];
      await this._czcionki(); if (!po) await faktury(this.renderer, q => this.hud.zaslona(null, 0.4 * q)); if (this.wrak()) cel = ['teren', 'brama']; if (cel[0] !== 'teren') await this.sala(cel[0]); this.hud.zaslona(null, 0.7);
      if (!tier.light && !po) { const l = Object.keys(this.plan); let k = 0; for (const s of l) { await this.sala(s).catch(e => console.error(s, e)); this.hud.zaslona(null, 0.7 + 0.3 * ++k / l.length); } }
      if (!this.on) this._wlacz(); this._stan(0); this.skocz(cel[0], cel[1], true); this.hud.zaslona(''); return true;
    } catch (e) { console.error(e); this.hud.zaslona(''); this.hud.uwaga(tr('Nie udało się wejść do środka. Spróbuj jeszcze raz.')); if (this.on) this.wyjdz(); return false; } finally { this.wchodzi = false; }
  }
  /** W elektrowni zgodnej ze schematem chodzi sie po samym modelu, w pozostalych po osobnych salach. */
  _teren() { const t = zgodna(this.app.plant.layout) && (this.poModelu ??= new Model(this)).przygotuj() ? this.poModelu : this.ziemia; if (t !== this.teren) { this.teren.koniec(); this.teren = t; } }
  async _czcionki() { await Promise.race([Promise.all([500, 600].map(w => document.fonts.load(`${w} 20px Barlow`, 'ąŻ1'))), new Promise(r => setTimeout(r, 1500))]).catch(() => {}); }
  _wlacz() { this.on = true; this.wstrzas.dispose(); this.hud.pokaz(true); document.body.classList.add('spacer'); this.scena.background = new THREE.Color(0x050607); this._sluchaj(true); this.app.card.hide(); this.app.focus = null; this.app._mark?.(null); if (this.vr) this.rece.wejscie(); this.app.walked?.(true); }
  /** Wraca do widoku z zewnatrz. */
  wyjdz() {
    if (!this.on) return; this.on = false; this.hud.pokaz(false); document.body.classList.remove('spacer', 'panel'); this._sluchaj(false); if (document.pointerLockElement) document.exitPointerLock(); this.szum.cisza(); this.teren.koniec(); this.rece.wyjscie(); this.app.reset(true); this.app.frame(); this.app.walked?.(false); this.app._page();
  }
  /** Karta zniknela razem z plotnem: spacer konczy sie bez pytania jej o cokolwiek. */
  porzuc() { const byl = this.on; this.on = false; this.hud.pokaz(false); this.hud.zaslona(''); document.body.classList.remove('spacer', 'panel'); this._sluchaj(false); if (document.pointerLockElement) document.exitPointerLock(); this.szum.cisza(); this.teren.koniec(); this.rece.wyjscie(); this._wyrzuc(); stan.uFakt.value = null; this.id = null; if (byl) { this.app.walked?.(false); this.hud.uwaga(tr('Karta graficzna nie utrzymała wnętrza. Możesz spróbować jeszcze raz.')); } }
  _wyrzuc() { this.wstrzas.dispose(); for (const s of this.sale.values()) s.dispose?.(); this.skutki.dispose(); this.okno.dispose(); this.sale.clear(); this.drzwi.clear(); this.swiat.clear(); this.plan = this.dane = this.tu = this.jezyk = null; this.skrzydla = this.zaProgiem = null; }
  dispose() { this.wyjdz(); this._wyrzuc(); stan.uFakt.value?.dispose(); stan.uFakt.value = null; }
  /** Karta zgubila obraz: to, co bylo tylko na niej, powstaje od nowa, a gracz zostaje tam, gdzie stal. */
  async odnow() { if (!this.on) { this._wyrzuc(); stan.uFakt.value = null; this.id = null; return; } const [k, p, y] = [this.tu, this.p.clone(), this.yaw]; this._wyrzuc(); stan.uFakt.value = null; this.id = null; if (await this.wejdz([k, 'wejscie'])) { this.p.copy(p); this.yaw = y; } }

  // ---- Sale ------------------------------------------------------------------------------------------------------
  /** Sala o tym kluczu, wczytana. */
  async sala(k) {
    const s = this.sale.get(k); if (s) return s.obietnica; const q = this.plan[k]; if (!q) throw new Error(`nie ma sali ${k}`);
    const o = { obietnica: (async () => { await faktury(this.renderer); const p = q.obcy ? await Obcy.wczytaj(this, q, this.dane.kind) : await new Pokoj(this.renderer, k, (await import(`./wnetrza/${q.plik}.js`))[q.fn], q.o, { mapa: q.mapa, dane: this.dane, odbita: q.odbita }).wczytaj(); p.klucz = k; this.sale.set(k, p); p.obietnica = Promise.resolve(p); this.swiat.add(p.root); p.root.visible = false; if (p.odbij) { this._stan(10); await this._zagotuj(p.root); p.odbij(); } return p; })() }; this.sale.set(k, o);
    try { return await o.obietnica; } catch (e) { this.sale.delete(k); throw e; }
  }
  /** Shadery sali albo calej elektrowni skladaja sie w tle, zanim cokolwiek z nich trzeba narysowac. */
  async _zagotuj(root) {
    // Telefon ma swoje stopnie, wiec czeka tylko na wnetrze chlodni, i to w tle: nim gracz tam dojdzie, shadery sa gotowe.
    if (tier.phone) { const w = this.app.plant.wSpacerze.filter(m => m.userData.wieza); if (w.length) brew(this.renderer, w, this.kamera, this.app.scene, [false]).catch(e => console.error(e)); return; }
    const l = []; root.traverse(o => { if ((o.isMesh || o.isLine || o.isPoints) && !Array.isArray(o.material)) l.push(o); }); await brew(this.renderer, l, this.kamera, root === this.app.scene ? root : this.scena).catch(e => console.error(e)); }
  get pokoj() { return this.sale.get(this.tu); }
  /** Zostaja najwyzej trzy sale, gdy karta ma malo pamieci. */
  _porzadek() { if (!tier.light) return; const zostaw = new Set([this.tu, ...Object.keys(this.pokoj?.d?.drzwi ?? {})]); for (const [k, s] of this.sale) if (s.ready && !zostaw.has(k)) { this.swiat.remove(s.root); s.dispose?.(); this.sale.delete(k); } }
  /** Przenosi gracza na wybrane miejsce, z krotkim sciemnieniem. */
  async skocz(sala, miejsce = 'wejscie', zaraz = false, ms = 170) {
    if (sala !== 'teren' && this.wrak(sala)) { this.hud.uwaga(tr('Tej hali już nie ma. Zostały po niej ruiny, które widać z terenu.')); return; } if (!zaraz) await this.mrok(1, ms);
    try { if (sala === 'teren') this.teren.stan(miejsce); else { const s = await this.sala(sala), m = s.d.miejsca[miejsce] ?? Object.values(s.d.miejsca)[0]; this.teren.koniec(); this.tu = sala; this._stoi(V(...m.pos), m.yaw); this.pitch = m.pitch ?? 0; this.nad = m.nad ? V(...m.nad) : null; this.pochyl.set(0, 0, 0); } } finally { this.mrok(0, ms); } this.idzie = this.patrzy = null; this.v.set(0, 0, 0); this._porzadek(); this.hud.miejsce();
  }
  _stoi(p, yaw) { this.p.copy(p); this.yaw = yaw; this.rece.stoi(); }
  /** Sciemnienie: na ekranie zaslona strony, a w goglach w samym obrazie. */
  mrok(v, ms = 170) { this.hud.mrok(v, ms); this.rece.ciemno = v; this.rece.wolno = ms > 300; return new Promise(r => setTimeout(r, v ? ms : 0)); }
  /** Czy reaktor rozerwal budynek: `sala` zawezza pytanie do hali reaktora. */
  wrak(sala = 'reaktor') { const S = this.app.plant.S, k = this.dane?.kind; return (S[17] > 0.5 || S[31] > 0.5 && k !== 'pwr' || k === 'rbmk' && S[19] > 0.02 && S[34] > 0.5 && S[55] > beat.second + 0.5) && k !== 'sub' && sala === 'reaktor'; }

  // ---- Klatka ------------------------------------------------------------------------------------------------------
  tick(dt, frame, whole) {
    const a = this.app, r = this.renderer; a.plant.step(dt); this._slychac(); this.klatka++; this.czas = (this.czas ?? 0) + dt;
    if (this.vr) { a.xr.update(dt, frame); this.rece.licz(dt); } else this._patrz(dt); this._ruch(dt); this.wstrzas.tick(dt, a.plant.S, this.dane.kind);
    a.fresh = (a.fresh ?? 0) - dt; if (a.fresh <= 0) { a.fresh = 0.35; a.ctl = null; a.news?.(); this.hud.pasek(); if (this.vr && this.rece.widzi(a.panel.mesh)) a.panel.draw(); }
    if (this.tu === 'teren') { this.teren.tick(dt, frame); return; }
    const p = this.pokoj; if (!p?.ready) return; const l = this._stan(dt); this._otwieraj(dt); for (const s of this.sale.values()) if (s.ready) s.root.visible = false; p.ustaw(this._m0 ??= new THREE.Matrix4()); p.root.visible = true; const widac = [p]; for (const q of this._sasiedzi()) { q.s.ustaw(q.m); q.s.root.visible = true; widac.push(q.s); }
    if (this.vr) this.rece.swiat(this.swiat); else { this.swiat.position.set(0, 0, 0); this.swiat.rotation.set(0, 0, 0); const { kat, krok } = this.wstrzas; this._pochyl(dt); this.kamera.position.set(this.p.x, this.p.y + OKO, this.p.z).add(krok).add(this.pochyl); this.kamera.rotation.set(this.pitch + kat[0], this.yaw + kat[1], kat[2]); this._kadr(); } this.swiat.updateMatrix(); this.swiat.updateMatrixWorld(true);
    if (!this.vr && p.celuj) this.hud.celuje(p.celuj(...this.promien(...(document.pointerLockElement || !this.mysz ? [] : this.mysz)))); else this.hud.celuje(false);
    if (this.jezyk !== isEnglish() && !this.wchodzi) { this.jezyk = isEnglish(); this.odnow(); return; }
    for (const s of widac) { s.drzy = this.wstrzas.drzy; s.zyj(a.plant.S, dt, a.plant, this.wstrzas); s.licz(this.klatka); } if (l) p.odbij?.(); this._skrzydla(p); ukos(r, this.vr); this.okno.tick(dt, widac); this.skutki.tick(dt, p); this.wstrzas.sale(dt, widac, p); this.szum.tick(dt); this.szum.alarm(dt, this.skutki); this.hud.tick(dt); odmiany(); if (!this.wchodzi) zawczasu(r, [p, ...this.sale.values()], this.scena, this.kamera, dt); const jak = r.toneMappingExposure, noc = 0.5 * (1 - this.lampy.k) * (1 - stan.uDzien.value.g); r.toneMappingExposure = OBRAZ + noc; klatka(r, this.scena, this.kamera, p, noc); r.toneMappingExposure = jak; a.load = { calls: r.info.render.calls, triangles: r.info.render.triangles };
  }
  _kadr() { const f = this.app.field; if (!f) return; const c = this.kamera, w = f.w / f.h, fov = w < 1 ? 78 : 66; if (Math.abs(c.aspect - w) > 1e-3 || c.fov !== fov) { c.aspect = w; c.fov = fov; c.updateProjectionMatrix(); } }
  _stan(dt) { const w = this.app.world, b = w.storm; stan.uBurza.value.set(b?.v ?? 0, b?.flash ?? 0); return this.lampy.licz(this.app.plant.S, dt, (dzien[w.kind === 'land' ? w.key : 'night'] ?? dzien.day).map(v => v * (1 - 0.6 * (b?.v ?? 0))), this.wstrzas.lampa, (LAMPY[w.kind === 'land' ? w.key : 'day'] ?? LAMPY.day)[HALE.has(this.tu) ? 0 : 1]); }
  /** Dzwieki awarii, takie jak na zewnatrz, tylko stlumione murem. */
  _slychac() { const s = this.app.sound, k = this.tu === 'teren' ? 1 : 0.7; for (const [n, ...a] of this.app.plant.havoc.heard.splice(0)) if (n === 'stop') { for (const q in s.loops) s.hold(q, 0); } else if (n === 'rumble') s.rumble(a[0] * k, ...a.slice(1)); else if (n === 'ogien') s.hold(n, a[0] * k, ...a.slice(1)); else if (n === 'deszcz') s.hold(n, a[0] * (k < 1 ? 0.3 : 1)); else s.play(n, (a[0] ?? 1) * k, a[1], a[2]); }

  // ---- Drzwi -------------------------------------------------------------------------------------------------------
  /** Macierz, ktora stawia sale za drzwiami `k` biezacej sali; miedzy scianami jest grubosc muru. */
  _za(d, e) { const n = V(...d.n), m = V(...e.n), yaw = Math.atan2(-n.x, -n.z) - Math.atan2(m.x, m.z); return new THREE.Matrix4().makeRotationY(yaw).setPosition(V(...d.pos).addScaledVector(n, -GRUBOSC)).multiply(new THREE.Matrix4().makeTranslation(-e.pos[0], -e.pos[1], -e.pos[2])); }
  _wrota(k) { const id = [this.tu, k].sort().join('|'); let w = this.drzwi.get(id); if (!w) this.drzwi.set(id, w = { otwarte: 0, chce: false }); return w; }
  _otwieraj(dt) {
    for (const [k, d] of Object.entries(this.pokoj.d.drzwi)) { const w = this._wrota(k), q = V(...d.pos).sub(this.p), blisko = Math.hypot(q.x, q.z) < 2.3 && Math.abs(q.y) < 1; const s = this.sale.get(k); if (blisko && this.plan[k] && !s && !this.wrak(k)) this.sala(k).catch(e => console.error(e)); const byl = w.chce; w.chce = blisko && (k === 'teren' || !!s?.ready) && !this.wrak(k) && !(this.pokoj.d.blokada && Object.keys(this.pokoj.d.drzwi).some(o => o !== k && this._wrota(o).otwarte > 0.02)); if (w.chce && !byl) this.szum.drzwi(); w.otwarte = clamp(w.otwarte + (w.chce ? 1 : -1) * dt * 1.7, 0, 1); }
    // Grodz okretu: kto na nia napiera, przechodzi do sasiedniego przedzialu ze sciemnieniem.
    for (const d of this.pokoj.d.przejscia ?? []) { const [n, l] = this._wzgl(d, this.p.x, this.p.z), pcha = n < 0.75 && Math.abs(l) < 0.7 && this.v.x * d.n[0] + this.v.z * d.n[2] < -0.3; d.t = pcha ? (d.t ?? 0) + dt : 0; if (d.t > 0.35) { d.t = 0; this.szum.drzwi(); this.skocz(...d.do); } }
  }
  _sasiedzi() { const l = []; for (const [k, d] of Object.entries(this.pokoj.d.drzwi)) { const w = this._wrota(k), s = this.sale.get(k); if (w.otwarte > 0.01 && s?.ready && s.d.drzwi[this.tu]) l.push({ s, k, m: this._za(d, s.d.drzwi[this.tu]) }); } return l; }
  /** Dwa skrzydla kazdych drzwi rozjezdzaja sie w grubosci muru. */
  _skrzydla(p) {
    if (!this.skrzydla) { const f = new Forma(), m = B.szary; K?.sale.nastaw(f); f.box([0, 0, -0.03], [1, 1, 0.03], { ...m, brud: 0.3 }, { faza: 0.004 }); K?.sale.uprosc(f, { drzwi: true }); this.skrzydlo = f.gotowe(f.uloz()).stale.g; this.skrzydla = Array.from({ length: 12 }, () => { const o = new THREE.Group(), a = [0, 1].map(() => new THREE.Mesh(this.skrzydlo)); a.forEach(q => { q.frustumCulled = false; o.add(q); }); this.swiat.add(o); return o; }); }
    let i = 0; const u = p.u ?? [...this.sale.values()].find(s => s.u)?.u; if (!u) return; p.farbaDrzwi ??= material('ruchome', u); for (const [k, d] of Object.entries(p.d.drzwi)) { const o = this.skrzydla[i++]; if (!o) break; const w = this._wrota(k).otwarte, e = w * w * (3 - 2 * w), n = V(...d.n); o.visible = true; o.position.set(...d.pos).addScaledVector(n, -GRUBOSC / 2); o.rotation.set(0, Math.atan2(n.x, n.z), 0); o.children.forEach((q, j) => { q.material = p.farbaDrzwi; q.position.set((j ? 0 : -d.w / 2) + (j ? 1 : -1) * e * (d.w / 2 + 0.02), 0, 0); q.scale.set(d.w / 2 - 0.003, d.h, 1); }); o.updateMatrixWorld(true); }
    const T = p.d.drzwi.teren; if (T && !this.zaProgiem) this.swiat.add(this.zaProgiem = swiat(T.w + 0.3, T.h + 0.2)); if (this.zaProgiem) { const m = this.zaProgiem; m.visible = !!T && this._wrota('teren').otwarte > 0.01; if (m.visible) { m.material.uniforms.uStrona.value = this.tu === 'korytarz' ? 1 : -1;  m.position.set(...T.pos).addScaledVector(V(...T.n), -GRUBOSC - 0.03); m.position.y += T.h / 2; m.rotation.set(0, Math.atan2(T.n[0], T.n[2]), 0); } }
    for (; i < this.skrzydla.length; i++) this.skrzydla[i].visible = false;
  }

  // ---- Chodzenie ---------------------------------------------------------------------------------------------------
  /** Wysokosc podlogi pod punktem, najblizej `y`; `null`, gdy tam nie ma na czym stac. */
  podloga(x, z, y, s = this.pokoj, gora = KROK, dol = 0.75) {
    if (this.tu === 'teren') return this.teren.podloga(x, z, y, gora, dol); let h = null; for (const q of s.podlogi) { const dx = x - q.x, dz = z - q.z; let w = q.y; if (q.r) { const d = Math.hypot(dx, dz); if (d > q.r || d < (q.r0 ?? 0) || q.bez?.some(b => x > b[0] && x < b[2] && z > b[1] && z < b[3])) continue; } else { const a = dx * q.c + dz * q.s, b = dz * q.c - dx * q.s; if (Math.abs(a) > q.hx || Math.abs(b) > q.hz) continue; if (q.dy) w += q.dy * (q.os === 'z' ? (b + q.hz) / (2 * q.hz) : (a + q.hx) / (2 * q.hx)); } if (w <= y + gora && w >= y - dol && (h === null || w > h)) h = w; }
    if (h === null && s) for (const [k, d] of Object.entries(s.d?.drzwi ?? {})) { const [n, l] = this._wzgl(d, x, z); if (n > -0.7 && n < 0.5 && Math.abs(l) < d.w / 2 + 0.05 && Math.abs(d.pos[1] - y) < 0.8) h = d.pos[1]; } return h;
  }
  /** Polozenie wzgledem drzwi: ile w glab sali i ile w bok. */
  _wzgl(d, x, z) { const dx = x - d.pos[0], dz = z - d.pos[2]; return [dx * d.n[0] + dz * d.n[2], dx * d.n[2] - dz * d.n[0]]; }
  /** Odpycha gracza od murow. */
  _pchnij(q) {
    const mury = this.tu === 'teren' ? this.teren.mury : this.pokoj.mury; for (let k = 0; k < 3; k++) { let ruszyl = false; for (const m of mury) { if (m.y1 < q.y + 0.34 || m.y0 > q.y + 1.8) continue; const dx = q.x - m.x, dz = q.z - m.z; if (m.r) { const d = Math.hypot(dx, dz), e = m.r + R; if (d < e && d > 1e-4) { q.x = m.x + dx / d * e; q.z = m.z + dz / d * e; ruszyl = true; } continue; }
      const a = dx * m.c + dz * m.s, b = dz * m.c - dx * m.s, ca = clamp(a, -m.hx, m.hx), cb = clamp(b, -m.hz, m.hz); let na = a - ca, nb = b - cb, d = Math.hypot(na, nb); if (d > R) continue; if (d < 1e-5) { const pa = m.hx - Math.abs(a), pb = m.hz - Math.abs(b); if (pa < pb) { na = Math.sign(a) || 1; nb = 0; d = -pa; } else { na = 0; nb = Math.sign(b) || 1; d = -pb; } } else { na /= d; nb /= d; } const e = R - d; q.x += (na * m.c - nb * m.s) * e; q.z += (na * m.s + nb * m.c) * e; ruszyl = true; } if (!ruszyl) break; }
    if (this.tu !== 'teren') for (const [k, d] of Object.entries(this.pokoj.d.drzwi)) { const w = this._wrota(k), [n, l] = this._wzgl(d, q.x, q.z); if (Math.abs(d.pos[1] - q.y) > 1.2 || Math.abs(l) > d.w / 2 + R || n > R + 0.02 || n < -1) continue; if (w.otwarte < 0.55) { q.x += d.n[0] * (R - n); q.z += d.n[2] * (R - n); } else if (n < R) { const e = clamp(l, -d.w / 2 + R * 0.8, d.w / 2 - R * 0.8) - l; q.x += e * d.n[2]; q.z -= e * d.n[0]; } }
  }
  /** Przesuwa o `dx`, `dz` z kolizjami, malymi krokami. Zwraca, ile naprawde przeszedl. */
  przesun(dx, dz) {
    const n = Math.max(1, Math.ceil(Math.hypot(dx, dz) / 0.12)), q = this.p.clone(), od = q.clone(); for (let i = 0; i < n; i++) { const t = q.clone(); const proba = (x, z) => { const s = q.clone(); s.x += x; s.z += z; this._pchnij(s); const h = this.podloga(s.x, s.z, q.y); if (h === null) return false; s.y = h; q.copy(s); return true; }; if (!proba(dx / n, dz / n) && !proba(dx / n, 0) && !proba(0, dz / n)) { q.copy(t); break; } }
    const s = Math.hypot(q.x - od.x, q.z - od.z); this.p.x = q.x; this.p.z = q.z; this.cel = q.y; return s;
  }
  _ruch(dt) {
    const zamiar = this.idzie, k = this.klawisze, s = this.tu === 'teren' ? this.teren.tempo : 1, w = V(); if (!this.vr) { const x = (k.has('KeyD') || k.has('ArrowRight') ? 1 : 0) - (k.has('KeyA') || k.has('ArrowLeft') ? 1 : 0), y = (k.has('KeyW') || k.has('ArrowUp') ? 1 : 0) - (k.has('KeyS') || k.has('ArrowDown') ? 1 : 0); if (x || y) { this.idzie = this.patrzy = this.nad = null; w.set(x, 0, -y).normalize().applyAxisAngle(UP, this.yaw).multiplyScalar((k.has('ShiftLeft') || k.has('ShiftRight') ? BIEG : IDZ) * s); } }
    if (this.patrzy) { const q = this.patrzy, x = q.o.x - this.p.x, z = q.o.z - this.p.z, L = Math.hypot(x, z), cel = Math.atan2(-x, -z), kat = Math.atan2(Math.sin(cel - this.yaw), Math.cos(cel - this.yaw)), up = Math.atan2(q.o.y - this.p.y - OKO, L) - this.pitch, e = 1 - Math.exp(-dt * 3.2); this.yaw += kat * e; this.pitch += up * e; if (!this.idzie && (q.t += dt) > 0.2 && (q.t > 1.6 || Math.abs(kat) + Math.abs(up) < 0.01)) this.patrzy = null; }
    if (this.idzie?.dalej?.length && Math.hypot(this.idzie.p.x - this.p.x, this.idzie.p.z - this.p.z) < 0.22) this.idzie.p = this.idzie.dalej.shift();
    if (this.idzie) { const d = V().subVectors(this.idzie.p, this.p); d.y = 0; const L = d.length(); if (L < 0.12 || this.idzie.stoi > 0.5) this.idzie = null; else w.copy(d).multiplyScalar(Math.min(1, L * 2.2) * Math.min(BIEG, 1.6 + L * 0.35) * s / L); }
    if (this.vr) w.add(this.rece.ruch); if (this.tu === 'teren' && this.teren.wspinaj?.(dt, w, zamiar)) return; this.v.lerp(w, 1 - Math.exp(-dt * 11)); if (this.v.lengthSq() > 1e-4) { const d = this.v.length() * dt, szedl = this.przesun(this.v.x * dt, this.v.z * dt); if (this.idzie) this.idzie.stoi = szedl < d * 0.25 ? this.idzie.stoi + dt : 0; this.szum.krok(szedl); this.hud.krok(szedl); this.rece.przesuniety(); }
    const h = this.podloga(this.p.x, this.p.z, this.p.y + 0.05); if (h !== null) this.p.y += (h - this.p.y) * (1 - Math.exp(-dt * 13)); if (this.tu !== 'teren') this._przejdz();
  }
  /** Za polowa muru gracz jest juz w sasiedniej sali. */
  _przejdz() {
    const p = this.pokoj; if (!p?.ready) return; for (const [k, d] of Object.entries(p.d.drzwi)) { const [n, l] = this._wzgl(d, this.p.x, this.p.z); if (n > -GRUBOSC / 2 || Math.abs(l) > d.w / 2 + 0.1 || Math.abs(d.pos[1] - this.p.y) > 1) continue; if (k === 'teren') { this.skocz('teren', this.tu === 'korytarz' ? 'tyl' : 'prog'); return; } const s = this.sale.get(k), e = s?.d?.drzwi?.[this.tu]; if (!e) return;
      const m = this._za(d, e).invert(); this.p.applyMatrix4(m); const kat = Math.atan2(m.elements[8], m.elements[10]); this.yaw += kat; this.v.applyAxisAngle(UP, kat); this.rece.obroc(kat); if (this.idzie) this.idzie.p.applyMatrix4(m); this.tu = k; this.rece.stoi(true); this._porzadek(); this.hud.miejsce(); s.odbij?.(); return; }
  }
  /** Gdzie na podloge trafia promien: `{p, dal}` albo `null`. Mury zaslaniaja. */
  wskaz(o, d, max = 40) {
    const mury = this.tu === 'teren' ? this.teren.mury : this.pokoj.mury; let t0 = max, mur = false; for (const m of mury) { if (m.b) continue; const t = promien(m, o, d); if (t !== null && t < t0) { t0 = t; mur = true; } }
    if (this.tu === 'teren') return this.teren.wskaz(o, d, t0); let best = null; for (const q of this.pokoj.podlogi) { const a = V(q.c, 0, q.s), L = q.dy ? q.dy / (2 * (q.os === 'z' ? q.hz : q.hx)) : 0, n = V(-L * (q.os === 'z' ? -q.s : q.c), 1, -L * (q.os === 'z' ? q.c : q.s)), c = V(q.x, q.y + q.dy / 2, q.z), v = d.dot(n); if (v > -1e-4) continue; const t = c.sub(o).dot(n) / v; if (t < 0 || t > t0 || best && t > best.dal) continue; const x = o.x + d.x * t - q.x, z = o.z + d.z * t - q.z; if (q.r ? Math.hypot(x, z) > q.r || q.bez?.some(b => x + q.x > b[0] && x + q.x < b[2] && z + q.z > b[1] && z + q.z < b[3]) : Math.abs(x * a.x + z * a.z) > q.hx || Math.abs(z * a.x - x * a.z) > q.hz) continue; best = { p: V(o.x + d.x * t, o.y + d.y * t, o.z + d.z * t), dal: t }; }
    if (!best && mur) { const p = o.clone().addScaledVector(d, t0 - 0.5), h = this.podloga(p.x, p.z, this.p.y + 0.1, this.pokoj, 0.6, 3); if (h !== null) best = { p: V(p.x, h, p.z), dal: t0 }; } return best;
  }

  // ---- Komputer i dotyk ------------------------------------------------------------------------------------------
  get miejsce() { return this.app.box ?? document.querySelector('#obraz') ?? document.body; }
  _sluchaj(v) {
    if (!v) { for (const [e, k, f, o] of this.nasluch ?? []) e.removeEventListener(k, f, o); this.nasluch = []; this.klawisze.clear(); return; } const on = (e, k, f, o) => { e.addEventListener(k, f, o); this.nasluch.push([e, k, f, o]); }; this.nasluch = []; const pole = this.miejsce, stop = e => { e.stopImmediatePropagation(); e.preventDefault(); }; const chodzi = /^(Key[WASD]|Arrow|Shift)/;
    on(window, 'keydown', e => { if (e.target.matches?.('input, select') || this.vr) return; if (chodzi.test(e.code)) { this.klawisze.add(e.code); stop(e); } else if (e.code === 'KeyM' || e.code === 'Tab') { stop(e); this.hud.lista(); } else if (e.code === 'KeyE' || e.code === 'Enter' && !e.target.matches?.('button')) { stop(e); this.uzyj(); } else if (e.code === 'Escape') { stop(e); if (this.hud.otwarta) this.hud.lista(false); else this.wyjdz(); } }, true); on(window, 'keyup', e => { this.klawisze.delete(e.code); if (chodzi.test(e.code)) e.stopImmediatePropagation(); }, true); on(window, 'blur', () => this.klawisze.clear());
    const palce = new Map(); let droga = 0, od = 0, wprost = false; on(pole, 'pointerdown', e => { if (this.vr || this.hud.na(e)) return; e.stopImmediatePropagation(); palce.set(e.pointerId, [e.clientX, e.clientY]); droga = 0; od = performance.now(); const wolna = e.pointerType === 'mouse' && !document.pointerLockElement && !this.bezMyszy;
      // Klikniecie prosto w przycisk nastawni naciska go; kazde inne oddaje mysz rozgladaniu.
      wprost = wolna && !!this.pokoj?.pick?.(...this.promien(e.clientX, e.clientY)); if (wolna && !wprost) this._zlap(); }, true);
    on(window, 'pointermove', e => { if (this.vr) return; this.mysz = e.pointerType === 'mouse' || palce.size ? [e.clientX, e.clientY] : null; if (document.pointerLockElement) { this._obrot(e.movementX, e.movementY, 0.0021); return; } const q = palce.get(e.pointerId); if (!q) return; const dx = e.clientX - q[0], dy = e.clientY - q[1]; droga += Math.abs(dx) + Math.abs(dy); palce.set(e.pointerId, [e.clientX, e.clientY]); if (palce.size === 1) this._obrot(-dx, -dy, 0.0042); }, true);
    const puszcza = e => { if (!palce.delete(e.pointerId) || this.vr) return; if (e.type === 'pointerup' && droga < 9 && performance.now() - od < 450) { if (document.pointerLockElement) this.uzyj(); else if (e.pointerType !== 'mouse' || this.bezMyszy || wprost) this.tup(e.clientX, e.clientY); } }; on(window, 'pointerup', puszcza, true); on(window, 'pointercancel', puszcza, true);
    on(document, 'pointerlockchange', () => { this.hud.mysz(!!document.pointerLockElement); if (!document.pointerLockElement) this.klawisze.clear(); }); on(document, 'pointerlockerror', () => { this.bezMyszy = true; this.hud.mysz(false); }); for (const k of ['click', 'dblclick', 'wheel', 'contextmenu']) on(pole, k, e => { if (!this.hud.na(e)) { e.stopImmediatePropagation(); if (k === 'contextmenu') e.preventDefault(); } }, true);
  }
  /** Mysz obraca glowa bez trzymania przycisku. Gdy przegladarka odmowi, zostaje przeciaganie. */
  _zlap() { const t = this.miejsce; try { const p = t.requestPointerLock?.(); if (!p?.catch) return; p.catch(() => { this.bezMyszy = true; this.hud.mysz(false); }); } catch { this.bezMyszy = true; } }
  _obrot(dx, dy, k) { if (Math.abs(dx) > 400 || Math.abs(dy) > 400) return; this.patrzy = null; this.yaw -= dx * k; this.pitch = clamp(this.pitch - dy * k, -1.45, 1.45); }
  _patrz() {}
  /** Przy pulpicie gracz pochyla sie nad tym, do czego podszedl: napisy na nim da sie wtedy przeczytac. Kto idzie dalej, prostuje sie. */
  _pochyl(dt) {
    const o = this.nad, z = V(); if (o) { z.copy(o).sub(this.p); z.y -= OKO; const L = z.length(), blisko = !this.idzie && L < 2.2; z.multiplyScalar(blisko ? clamp(L - 0.66, 0, Math.min(0.85, 0.62 * L)) / L : 0); } this.pochyl.lerp(z, 1 - Math.exp(-dt * 5)); if (this.pochyl.lengthSq() < 1e-7) this.pochyl.set(0, 0, 0);
  }
  /** Promien od oka przez punkt ekranu (albo przez srodek). */
  promien(x, y) { const f = this.app.field, n = x === undefined ? V(0, 0, 0.5) : V((x - f.x) / f.w * 2 - 1, 1 - (y - f.y) / f.h * 2, 0.5), c = this.tu === 'teren' ? this.app.camera : this.kamera; c.updateMatrixWorld(); const o = V().setFromMatrixPosition(c.matrixWorld), d = n.unproject(c).sub(o).normalize(); if (this.tu === 'teren') { o.copy(this.p); o.y += OKO; } return [o, d]; }
  /** Stukniecie: uzywa tego, co pod palcem, a jak nic tam nie ma, idzie w to miejsce. */
  tup(x, y) { const [o, d] = this.promien(x, y); if (this.uzyj(o, d)) return; const c = this.wskaz(o, d); if (c) { this.idzie = { p: c.p, stoi: 0, drabina: c.drabina }; this.patrzy = this.nad = null; this.hud.cel(x, y); } }
  /** Przyciski i przelaczniki w zasiegu reki: na razie ma je nastawnia. */
  uzyj(o, d) { if (!o) [o, d] = this.promien(); const p = this.pokoj; if (!p?.pick) return false; if (!this.vr && this._podejdz(p, o, d)) return true; const a = p.pick(o, d); if (!a) return false; a.act?.(); this.szum.pstryk(); return true; }
  /** Przyrzad dalej niz na wyciagniecie reki: gracz podchodzi do niego dookola mebli i patrzy na niego. Oddaje, czy stukniecie bylo w przyrzad, na ktory jeszcze za wczesnie. */
  _podejdz(p, o, d) {
    const c = p.szukaj?.(o, d); if (!c) return false; if (c.dal < REKA) { p.s.tell(c.q, c.act ? 0.8 : 3); return false; } const m = p.podejscie(c.pos, c.n), l = m && p.trasa(this.p, m.pos); if (!l) return false; const cel = V(...c.pos); p.s.tell(c.q, 6);
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) { this.mrok(1).then(() => { this._stoi(V(...m.pos), m.yaw); this.pitch = m.pitch; this.nad = cel; this.mrok(0); }); return true; } const [p0, ...dalej] = l.map(q => V(q[0], 0, q[1])); this.idzie = { p: p0, dalej, stoi: 0 }; this.patrzy = { o: cel, t: 0 }; this.nad = cel; return true;
  }
  /** Lista miejsc do skoku: [sala, miejsce, nazwa]. */
  lista() { return [...(this.teren.lista?.() ?? []), ...spisMiejsc(this.plan, this.dane.kind, (s, m) => s === 'teren' ? this.teren.ma(m) : this.sale.get(s)?.d ? m in this.sale.get(s).d.miejsca : undefined).filter(([s]) => s !== 'teren' || !this.teren.model)]; }
  /** Sala, w ktorej slychac i widac gracza; na modelu mowi to jego polozenie. */
  get gdzie() { return this.tu === 'teren' ? this.teren.sala ?? 'teren' : this.tu; }
  /** Polozenie do zapamietania na czas zmiany wygladu i powrot do niego. */
  zapis() { return this.tu === 'teren' && this.teren.zapis?.() || this.p.toArray(); }
  postaw(p) { if (this.tu === 'teren' && this.teren.postaw) this.teren.postaw(p); else this.p.fromArray(p); }
}

/** Odleglosc, na ktorej promien wchodzi w mur. */
function promien(m, o, d) {
  if (m.r) { const x = o.x - m.x, z = o.z - m.z, a = d.x * d.x + d.z * d.z, b = x * d.x + z * d.z, c = x * x + z * z - m.r * m.r, q = b * b - a * c; if (q < 0 || a < 1e-9) return null; const t = (-b - Math.sqrt(q)) / a, y = o.y + d.y * t; return t > 0 && y > m.y0 && y < m.y1 ? t : null; }
  const x = o.x - m.x, z = o.z - m.z, O = [x * m.c + z * m.s, o.y, z * m.c - x * m.s], D = [d.x * m.c + d.z * m.s, d.y, d.z * m.c - d.x * m.s], lo = [-m.hx, m.y0, -m.hz], hi = [m.hx, m.y1, m.hz]; let a = 0, b = 1e9; for (let i = 0; i < 3; i++) { if (Math.abs(D[i]) < 1e-9) { if (O[i] < lo[i] || O[i] > hi[i]) return null; continue; } let s = (lo[i] - O[i]) / D[i], t = (hi[i] - O[i]) / D[i]; if (s > t) [s, t] = [t, s]; a = Math.max(a, s); b = Math.min(b, t); if (a > b) return null; } return a > 0 ? a : null;
}
