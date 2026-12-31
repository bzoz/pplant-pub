// Gogle w czasie spaceru: teleport lukiem, plynny ruch i obrot galka (albo obrot skokowy), wysokosc oczu i winieta. Swiat przesuwa sie wokol gracza, a kamera nigdy nie drga.
import * as THREE from 'three';
import { Shader } from '../tier.js';
import { tr } from '../words.js';
import { Panel } from '../panel.js';
const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), UP = V(0, 1, 0), clamp = (v, a, b) => Math.min(b, Math.max(a, v)), N = 40, SKOK = Math.PI / 6, KRECI = 1.9, CHOD = 2.6, WZNOSI = 0.9;

/** Tablica z miejscami: w grze stoi obok tabletu, bo na tablecie jest sama gra. */
class Tablica extends Panel {
  constructor(rece) { super(rece.sp.app); this.rece = rece; }
  _build() {
    const P = 48, W = this.w - 2 * P, s = this.rece.sp, o = this.rece.nowina; if (o) { // Co sie stalo: tytul, zdania po wierszu i przyciski.
      const l = [{ kind: 'title', x: P, y: 60, w: W, h: 92, label: o.tytul }], wiersze = []; for (const q of o.tekst.split(' ')) { const w = wiersze.at(-1); if (w !== undefined && w.length + q.length < 46) wiersze[wiersze.length - 1] = `${w} ${q}`; else wiersze.push(q); } wiersze.forEach((t, i) => l.push({ kind: 'text', x: P, y: 200 + i * 54, w: W, h: 44, label: t, color: '#eef3fc' })); let y = 240 + wiersze.length * 54; for (const [i, [napis, f]] of (o.guziki.length ? o.guziki : [[tr('Zamknij'), null]]).entries()) { l.push({ kind: 'button', x: P, y, w: W, h: 104, label: napis, on: !i, act: () => { s.hud.wiesc(null); f?.(); } }); y += 122; } return l;
    }
    return [{ kind: 'title', x: P, y: 40, w: W, h: 92, label: tr('Miejsca') }, ...this.rece.widgety(P, W, 150), { kind: 'button', x: P, y: 1190, w: W / 2 - 6, h: 84, label: tr('Wróć do makiety'), act: () => s.wyjdz() }, { kind: 'button', x: P + W / 2 + 6, y: 1190, w: W / 2 - 6, h: 84, label: tr('Zamknij'), act: () => this.rece.tablica(false) }];
  }
}

export class Rece {
  constructor(spacer) {
    this.sp = spacer; this.ruch = V(); this.srodek = V(); this.ciemno = this.mrok = this.wokol = 0; this.glowa = V();
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array(3 * N), 3)); this.luk = new THREE.Line(g, new THREE.LineBasicMaterial({ color: 0xffd23f, toneMapped: false })); this.luk.frustumCulled = false; this.luk.visible = false; this.luk.renderOrder = 23;
    this.krag = new THREE.Mesh(new THREE.RingGeometry(0.24, 0.31, 48).rotateX(-Math.PI / 2), new THREE.MeshBasicMaterial({ color: 0xffd23f, toneMapped: false, side: THREE.DoubleSide, depthTest: false, transparent: true })); this.krag.visible = false; this.krag.renderOrder = 24;
    // Winieta przy plynnym ruchu i sciemnienie przy teleporcie: jeden prostokat na oko.
    this.w = { uWokol: { value: 0 }, uMrok: { value: 0 } }; this.zaslona = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), new Shader({ uniforms: this.w, transparent: true, depthTest: false, depthWrite: false, vertexShader: 'varying vec2 vK; void main() { vK = (position.xy + vec2(projectionMatrix[2][0], projectionMatrix[2][1])) / vec2(projectionMatrix[0][0], projectionMatrix[1][1]); gl_Position = vec4(position.xy, 0., 1.); }', fragmentShader: 'varying vec2 vK; uniform float uWokol, uMrok; void main() { gl_FragColor = vec4(0., 0., 0., max(uMrok, uWokol * smoothstep(mix(1.7, .6, uWokol), mix(2.2, 1.1, uWokol), length(vK)))); }' })); this.zaslona.frustumCulled = false; this.zaslona.renderOrder = 30; this.zaslona.visible = false;
  }
  get xr() { return this.sp.app.xr; }
  /** W goglach rece i panel przechodza do sceny spaceru, a po wyjsciu wracaja. */
  wejscie() { this.w1 = true; this.przenies(true); this.sp.app.tab = 'cuts'; this.sp.app.panel.draw(true); }
  wyjscie() { if (!this.w1) return; this.w1 = this.gotowe = false; this.tablica(false); this.przenies(false); this.zaslona.visible = false; this.sp.app.panel.draw(true); }
  przenies(v) { const a = this.sp.app, do_ = v && this.sp.tu !== 'teren' ? this.sp.scena : a.scene; for (const o of [a.xr.scene, a.panel.mesh, ...this.tab ? [this.tab.mesh] : [], this.luk, this.krag, this.zaslona]) if (o.parent !== do_) do_.add(o); this.zaslona.visible = v; }
  _glowa() { return this.glowa.setFromMatrixPosition(this.sp.renderer.xr.getCamera().matrixWorld); }
  /** Srodek ukladu gogli w sali: tak, zeby glowa byla nad `p`. */
  stoi() { if (!this.sp.vr) return; const g = this._glowa().clone().setY(0).applyAxisAngle(UP, this.sp.yaw0 = this._kierunek()); this.srodek.copy(this.sp.p).sub(g); this.srodek.y = this._dno(); this.przenies(true); }
  /** Wysokosc oczu ustawiona galka: kto siedzi, podnosi sie do wzrostu stojacego. Zostaje na nastepny raz; oczy sa zawsze od 0,5 do 3 m nad podloga. */
  get wzrost() { return clamp(this.sp.opcje.wzrost || 0, 0.5 - this.glowa.y, 3 - this.glowa.y); }
  _dno() { return this.sp.p.y + this.wzrost; }
  _wznies(d) { const byl = this.wzrost; this.sp.opcje.wzrost = byl + d; this.sp.opcje.wzrost = this.wzrost; this.srodek.y += this.wzrost - byl; this.kreci = true; this.zapisz = 0.6; }
  /** Obrot ukladu tak, zeby gracz patrzyl tam, gdzie kaze miejsce. */
  _kierunek() { const d = V(0, 0, -1).transformDirection(this.sp.renderer.xr.getCamera().matrixWorld), glowa = Math.atan2(-d.x, -d.z); return this.sp.yaw - glowa; }
  przesuniety() { if (this.sp.vr) this._zszyj(); }
  _zszyj() { const g = this.glowa.clone().setY(0).applyAxisAngle(UP, this.sp.yaw0 ?? 0); this.srodek.set(this.sp.p.x - g.x, this._dno(), this.sp.p.z - g.z); }
  obroc(kat) { if (!this.sp.vr) return; this.sp.yaw0 = (this.sp.yaw0 ?? 0) + kat; this._zszyj(); }
  /** Czy gracz ma tablice przed oczami: wyslanie jej na karte kosztuje kilka milisekund, wiec za plecami sie nie odswieza. */
  widzi(m) { if (!m?.visible) return false; const c = this.sp.renderer.xr.getCamera().matrixWorld; return V(0, 0, -1).transformDirection(c).dot(V().setFromMatrixPosition(m.matrixWorld).sub(V().setFromMatrixPosition(c)).normalize()) > 0.62; }
  /** Raz na klatke przed ruchem: gdzie w sali jest glowa gracza. */
  licz(dt) {
    const s = this.sp, a = s.app; this._glowa(); s.yaw0 ??= 0; if (!this.gotowe && this.glowa.y > 0.2) { this.gotowe = true; this.stoi(); if (a.panel.point) this.tablica(true); } const g = this.glowa.clone().setY(0).applyAxisAngle(UP, s.yaw0).add(this.srodek), dx = g.x - s.p.x, dz = g.z - s.p.z;
    // Prawdziwy krok gracza przez sciane nie przechodzi: sala zostaje, a on staje przed nia.
    if (Math.hypot(dx, dz) > 0.002) { s.przesun(dx, dz); if (Math.hypot(g.x - s.p.x, g.z - s.p.z) > 0.35) this._zszyj(); } if (this.zapisz > 0 && (this.zapisz -= dt) <= 0) this._pamietaj(); this.srodek.y += (this._dno() - this.srodek.y) * (1 - Math.exp(-dt * 12)); const d = V(0, 0, -1).transformDirection(s.renderer.xr.getCamera().matrixWorld); s.yaw = Math.atan2(-d.x, -d.z) + s.yaw0;
    this.ruch.set(0, 0, 0); if (s.opcje.plynnie && this.galki) { const [x, y] = this.galki; if (x || y) { const l = Math.min(1, Math.hypot(x, y)); this.ruch.set(x, 0, y).applyAxisAngle(UP, s.yaw).setLength(CHOD * l * (s.tu === 'teren' ? s.teren.tempo : 1) * (this.biegnie ? 1.8 : 1)); } } this.galki = null; const w = s.opcje.winieta && (s.v.lengthSq() > 0.09 || this.kreci) ? 1 : 0; this.kreci = false; this.wokol += (w - this.wokol) * (1 - Math.exp(-dt * 9)); this.mrok += (this.ciemno - this.mrok) * (1 - Math.exp(-dt * (this.wolno ? 4 : 18))); this.w.uWokol.value = this.wokol; this.w.uMrok.value = this.mrok > 0.98 ? 1 : this.mrok; this._celuj(); this.przenies(true); this._tablica(); this._palce(); if (this.gotowe && (this.spij = (this.spij ?? 0) - dt) < 0) { this.spij = 0.5; if (this.widzi(this.tab?.mesh)) this.tab.draw(); }
  }
  _pamietaj() { try { localStorage.setItem('elektrownia-spacer', JSON.stringify(this.sp.opcje)); } catch {} }
  /** Pokazuje albo chowa tablice z miejscami, po prawej od tego, na co gracz patrzy. */
  tablica(v = !this.tab?.mesh.visible) {
    if (!v) { if (this.tab) this.tab.mesh.visible = false; return; } this.tab ??= new Tablica(this); const m = this.tab.mesh, oko = this._glowa(), d = V(0, 0, -1).transformDirection(this.sp.renderer.xr.getCamera().matrixWorld); d.y = 0; if (d.length() < 0.1) d.set(0, 0, -1); m.position.copy(d.normalize().applyAxisAngle(UP, -0.62).multiplyScalar(0.72)).add(oko); m.position.y = oko.y - 0.28; m.lookAt(oko.x, oko.y - 0.05, oko.z); m.visible = true; this.przenies(true); m.updateWorldMatrix(true, false); this.tab.draw(true);
  }
  /** Nowina staje przed graczem na tablicy; `null` ja zdejmuje. */
  wiesc(o) { if (!o && !this.nowina) return; this.nowina = o; if (!this.sp.vr) return; if (o) this.tablica(true); else if (this.tab?.mesh.visible) this.tablica(false); }
  /** Drugi przycisk kontrolera: lista miejsc. Na stronie jest zakladka panelu, w grze osobna tablica. */
  hudVr() { const a = this.sp.app; if (a.panel.point) this.tablica(); else { a.setTab('cuts'); a.summon(this._glowa().clone(), null); } }
  _tablica() {
    const t = this.tab; if (!t?.mesh.visible) return; if (t.mesh.position.distanceTo(this.glowa) > 1.9) { this.tablica(false); return; } let na = null;
    for (const a of this.xr.arms) { a.plansza = null; if (!a.live || a.held || a.over) { a.nacisk = false; continue; } const p = this.xr._panel(a, t); if (!p) { a.nacisk = false; continue; } const q = t.at(...p.uv); a.plansza = q; a.naTablicy = true; na ??= q; a.beam.visible = !p.near; a.beam.scale.z = p.t; a.dot.visible = !p.near; a.dot.position.copy(a.o).addScaledVector(a.d, p.t); a.dot.scale.setScalar(0.0035 + p.t * 0.0028); if (p.near) { const w = p.z < 0.006; if (w && !a.nacisk && q) { t.press(q, p.uv[0]); a.buzz(0.5, 24); } a.nacisk = w; } }
    t.hover(na);
  }
  /** Palec albo czubek kontrolera wciska przyciski nastawni; drugi raz dopiero, gdy sie od nich oderwie. */
  _palce() { const p = this.sp.pokoj; for (const a of this.xr.arms) { if (!a.live || !p?.dotknij || this.sp.tu === 'teren' || a.over?.near || a.nacisk) { a.wcisk = false; continue; } const q = p.dotknij(a.tip); if (q && !a.wcisk) { q.act(); a.buzz(0.6, 24); this.sp.szum.pstryk(); } a.wcisk = !!q; } }
  /** Ustawia sale wokol gracza. */
  swiat(o) { const y = this.sp.yaw0 ?? 0; o.rotation.set(0, -y, 0); o.position.copy(this.srodek).negate().applyAxisAngle(UP, -y); }
  teren(r, k) { r.scale.setScalar(k); this.swiat(r); const c = this.sp.app.camera; if (c.near !== 0.08 || c.far !== 14000) { c.near = 0.08; c.far = 14000; c.updateProjectionMatrix(); } }
  // ---- Kontrolery (wola je `xr.js`) --------------------------------------------------------------------------------
  /** Lewa galka chodzi (wcisnieta: biegnie), prawa obraca plynnie albo skokiem, a w przod i w tyl podnosi i opuszcza oczy. Teleport jest pod spustem, a bez plynnego ruchu takze pod lewa galka. */
  galka(a, dt) {
    const g = a.source.gamepad; if (!g || a.bare) return; const x = g.axes[2] ?? 0, y = g.axes[3] ?? 0, m = v => Math.abs(v) < 0.18 ? 0 : v, lewa = a.source.handedness === 'left'; if (lewa && this.sp.opcje.plynnie) { if (m(x) || m(y)) { this.galki = [m(x), m(y)]; if (g.buttons[3]?.pressed) this.biegnie = true; } else this.biegnie = false; } else { if (this.sp.opcje.obrot) { if (m(x) && Math.abs(y) < 0.7) { this.obroc(-Math.sign(x) * ((Math.abs(x) - 0.18) / 0.82) ** 1.4 * KRECI * Math.min(dt, 0.05)); this.kreci = true; } } else if (Math.abs(x) > 0.7 && !a.skok && Math.abs(y) < 0.7) { a.skok = true; this.obroc(-Math.sign(x) * SKOK); a.buzz(0.2, 12); } else if (Math.abs(x) < 0.4) a.skok = false; if (!lewa) { if (Math.abs(y) > 0.25 && Math.abs(y) > Math.abs(x)) this._wznies(-Math.sign(y) * ((Math.abs(y) - 0.25) / 0.75) ** 1.4 * WZNOSI * Math.min(dt, 0.05)); } else if (y < -0.7) this.celuje = a; else if (this.celuje === a && !a.trzyma && y > -0.35) this._skok(a); }
    const b = [4, 5].map(k => !!g.buttons[k]?.pressed); if (b[0] && !a.b?.[0]) { this.sp.app.summon(this._glowa().clone(), a); a.buzz(); } if (b[1] && !a.b?.[1]) { this.hudVr(); a.buzz(); } a.b = b;
  }
  /** Spust: naciska to, na co wskazuje promien, a gdy nic tam nie ma, celuje teleportem. Dlon bez kontrolera tak samo, szczypiac. */
  spust(a) { if (a.plansza && this.tab?.mesh.visible) { this.tab.press(a.plansza, 0); a.buzz(0.5, 24); return; } const s = this.sp, [o, d] = this._promien(a); if (s.uzyj(o, d)) { a.buzz(0.5, 20); return; } this.celuje = a; a.trzyma = true; }
  pusc(a) { a.trzyma = false; if (this.celuje === a) this._skok(a); }
  /** Promien reki w ukladzie sali. */
  _promien(a) { const y = this.sp.yaw0 ?? 0; return [a.o.clone().applyAxisAngle(UP, y).add(this.srodek), a.d.clone().applyAxisAngle(UP, y)]; }
  _celuj() {
    const a = this.celuje, p = this.luk.geometry.attributes.position; this.cel = null; this.luk.visible = this.krag.visible = false; if (!a?.live) return; const s = this.sp, [o, d] = this._promien(a), v = d.clone().multiplyScalar(7.4), q = o.clone(), y = s.yaw0 ?? 0, naz = w => w.clone().sub(this.srodek).applyAxisAngle(UP, -y); let k = 0; const dt = 0.045; for (; k < N; k++) { const w = naz(q); p.setXYZ(k, w.x, w.y, w.z); if (this.cel) continue; const kr = v.clone().multiplyScalar(dt), L = kr.length(), c = s.wskaz(q, kr.clone().normalize(), L); if (c) { q.copy(c.p); this.cel = c.p; } else { q.add(kr); v.y -= 9.8 * dt; if (q.y < s.p.y - 12) break; } }
    for (let j = k; j < N; j++) p.setXYZ(j, p.getX(Math.max(0, k - 1)), p.getY(Math.max(0, k - 1)), p.getZ(Math.max(0, k - 1))); p.needsUpdate = true; this.luk.visible = true; const c = this.cel ? 0xffd23f : 0xe5484d; this.luk.material.color.set(c); if (this.cel) { this.krag.visible = true; this.krag.position.copy(naz(this.cel)); this.krag.position.y += 0.02; }
  }
  async _skok(a) { this.celuje = null; const c = this.cel; if (!c) return; a.buzz(0.4, 24); const s = this.sp; await s.mrok(1); const q = c.clone(); s._pchnij(q); const h = s.podloga(q.x, q.z, q.y + 0.1); if (h !== null) { s.p.set(q.x, h, q.z); s.v.set(0, 0, 0); this._glowa(); this._zszyj(); } s.mrok(0); }
  /** Przyciski na panelu w goglach: [rodzaj, napis, stan, dzialanie]. */
  widgety(P, W, y) {
    const s = this.sp, l = [], w = (W - 12) / 2, spis = s.lista().slice(0, 28), co = !!s.pokoj?.pokaz, r = Math.min(82, ((y < 200 ? 1186 : 1026) - y - 178) / (Math.ceil(spis.length / 2) + co)); /* Na panelu jest mniej miejsca niz na osobnej tablicy. */ spis.forEach(([k, m, n], i) => l.push({ kind: 'button', x: P + (i & 1) * (w + 12), y: y + (i >> 1) * r, w, h: r - 8, label: tr(n), on: false, act: () => s.skocz(k, m) })); y += Math.ceil(spis.length / 2) * r; if (co) { l.push({ kind: 'button', x: P, y, w: W, h: r - 8, label: tr('Pokaż, co działa'), on: false, act: () => s.pokoj.pokaz(12) }); y += r; } y += 6; const ust = (k, n, x = P, szer = W) => { l.push({ kind: 'switch', x, y, w: szer, h: 78, label: tr(n), on: s.opcje[k], act: () => { s.opcje[k] = !s.opcje[k]; this._pamietaj(); } }); y += 86; }; ust('plynnie', 'Płynny ruch', P, w); y -= 86; ust('obrot', 'Płynny obrót', P + w + 12, w); ust('winieta', 'Przyciemnianie boków w ruchu'); return l;
  }
}
