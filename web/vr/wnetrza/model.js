// Spacer po tym samym modelu, ktory widac z zewnatrz: zamiast osobnych sal gracz chodzi po pomostach i drabinach (`uklad.js`) miedzy tymi samymi urzadzeniami,
// tylko calymi i zamknietymi. Do srodka widac dopiero to, co naprawde sie otworzylo. Polozenie gracza jest w metrach od srodka rysunku.
import * as THREE from 'three';
import { rysuj } from '../styl.js';
import { tr, isEnglish, dopisz } from '../words.js';
import { base } from '../look.js';
import { Teren } from './teren.js';
import { Wskazniki } from './wskazniki.js';
import { rysujTabliczke } from '../opisy.js';
import { tier } from '../tier.js';
import { kat } from '../komin.js';
import './slowa.js';
const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z);
dopisz({
  'Obudowa reaktora': 'Containment', 'Hala paliwa': 'Fuel hall', 'Hala reaktora': 'Reactor hall', 'Schody': 'Stairs', 'Reaktor': 'Reactor', 'Chłodnia': 'Cooling tower', 'Reaktor z wytwornicą pary': 'Reactor and steam generator', 'Przed reaktorem': 'In front of the reactor', 'Przed wytwornicą pary': 'In front of the steam generator',
  'Nad reaktorem': 'Above the reactor', 'Pod reaktorem': 'Below the reactor', 'Pod reaktorem, przy pompie obiegowej': 'Below the reactor, next to the main pump', 'Przy pompie obiegowej': 'Next to the main pump', 'Przed walczakiem': 'In front of the steam drum', 'Główny zawór pary': 'Main steam valve', 'Na brzegu basenu': 'At the edge of the pool',
  'Pokrywa reaktora': 'Reactor head', 'Przy pokrywie reaktora': 'Next to the reactor head', 'Przy gorącej rurze': 'Next to the hot leg', 'Góra wytwornicy pary': 'Top of the steam generator', 'Góra wytwornicy i stabilizatora': 'Top of steam generator and pressurizer', 'Galeria przy skraplaczu': 'Condenser gallery', 'Szyb nad reaktorem zalewa woda, więc trzeba z niego wyjść.': 'The reactor cavity is being flooded, so you have to leave it.',
  'Reaktor RBMK': 'RBMK reactor', 'Walczak': 'Steam drum', 'Pompa obiegowa': 'Main pump', 'Zawór bezpieczeństwa': 'Safety valve', 'Nad walczakiem': 'Above the steam drum', 'Wtrysk awaryjny': 'Emergency injection',
  'Dostawa paliwa': 'Fuel delivery', 'Drzwi do nastawni': 'Control room door', 'Pod turbiną': 'Under the turbine', 'Wejście do chłodni': 'Cooling tower entrance', 'W chłodni': 'Inside the cooling tower', 'Wyjście z chłodni': 'Way out of the tower',
  'Zbiornik ciśnieniowy': 'Pressure vessel', 'Basen na paliwo': 'Fuel pool', 'Rdzeń z prętami': 'Core with control rods', 'Zawór': 'Valve', 'Skraplacz': 'Condenser', 'Generator': 'Generator', 'Turbina': 'Turbine',
});

/** Barwy tabliczek: nazwa urzadzenia na barierce i napis nad przejsciem. */
const STYLE = { nazwa: ['#f1efe6', '#1c2430'], drzwi: ['#1f5a94', '#f3f8ff'] };
/** Wszystkie tabliczki jednej elektrowni na jednym obrazku i w jednej siatce. */
function tablice(wszystkie) {
  const lista = wszystkie.filter(t => t.styl !== 'rura'), rury = wszystkie.filter(t => t.styl === 'rura').sort((a, b) => b.h - a.h), H = 48, W = 512, kol = 2, n = Math.ceil(lista.length / kol), c = document.createElement('canvas');
  // Tabliczki rur maja rozne wymiary, wiec ukladaja sie polkami pod zwyklymi: na polce leza tabliczki podobnej wysokosci.
  const Z = tier.light ? 6 : 9; let px = 0, py = n * H, pw = 0; for (const t of rury) { const s = Z / Math.sqrt(t.h / t.miara), w = Math.ceil(t.w * s), h = Math.ceil(t.h * s); if (px + w > W * kol) { px = 0; py += pw; pw = 0; } t.na = [px, py, w, h, s]; px += w; pw = Math.max(pw, h); }
  const wys = Math.ceil(Math.max(H, py + pw) / 4) * 4; c.width = W * kol; c.height = wys; const g = c.getContext('2d'), P = [], U = [], I = []; g.textAlign = 'center'; g.textBaseline = 'middle';
  const plyta = (t, x, y, w, h) => { const C = Math.cos(t.yaw), S = Math.sin(t.yaw), b = P.length / 3; for (const [a, d] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) { P.push(t.x + C * a * t.w / 2, t.y + d * t.h / 2, t.z - S * a * t.w / 2); U.push((x + 1 + (a + 1) / 2 * (w - 2)) / c.width, 1 - (y + 1 + (1 - d) / 2 * (h - 2)) / wys); } I.push(b, b + 1, b + 2, b, b + 2, b + 3); };
  for (const t of rury) { const [x, y, w, h, s] = t.na; rysujTabliczke(g, t, x, y, w, h, s); plyta(t, x, y, w, h); } g.textAlign = 'center'; g.textBaseline = 'middle';
  lista.forEach((t, k) => {
    const x = (k % kol) * W, y = Math.floor(k / kol) * H, s = tr(t.tekst), szer = Math.min(W, H * t.w / t.h), [tlo, pismo] = STYLE[t.styl]; g.fillStyle = tlo; g.fillRect(x, y, szer, H); g.fillStyle = pismo; let px = 34; g.font = `600 ${px}px Barlow, system-ui, sans-serif`; const m = g.measureText(s).width; if (m > szer - 16) { px *= (szer - 16) / m; g.font = `600 ${px}px Barlow, system-ui, sans-serif`; } g.fillText(s, x + szer / 2, y + H / 2 + 2);
    plyta(t, x, y, szer, H);
  });
  const G = new THREE.BufferGeometry(); G.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); G.setAttribute('uv', new THREE.Float32BufferAttribute(U, 2)); G.setIndex(I); const map = new THREE.CanvasTexture(c); map.colorSpace = THREE.SRGBColorSpace; map.anisotropy = 4; const m = new THREE.Mesh(G, new THREE.MeshBasicMaterial({ map })); m.frustumCulled = false; m.matrixAutoUpdate = false; m.material.addEventListener('dispose', () => map.dispose()); return m;
}

export class Model extends Teren {
  constructor(spacer) { super(spacer); this.model = true; this.skala = 1; this.strefa = null; }
  /** Rozerwany budynek reaktora nie ma juz pomostow, ale chlodnia stoi dalej, wiec z niej nikt nie wychodzi od razu. */
  get rozerwana() { return this.sp.dane?.kind !== 'pwr' && this.sp.wrak(); }
  /** Zamiast sal zostaje sama nastawnia; wychodzi sie z niej z powrotem na poziom turbiny. */
  plan(p) { return { sterownia: { ...p.sterownia, wyjscie: ['teren', 'nastawnia'] } }; }
  get start() { return ['teren', this.miejsca[0]?.k ?? 'drzwi']; }
  get U() { return this.app.plant.layout.unit / this.skala; }
  /** Pomosty powstaja przy pierwszym wejsciu; `true`, gdy jest po czym chodzic. */
  przygotuj() { this._bryly(); return !!this.kladki; }
  _bryly() {
    const p = this.app.plant, c = p.c; if (this.dla === c) return; super._bryly(); this.zewn = { mury: this.mury, dachy: this.dachy }; this.kladki = p.pomosty(); this.zestawy = new Map(); this.miejsca = this.kladki?.miejsca ?? []; this.wieza = this.kladki?.strefy.find(s => s.skala)?.skala; this.strefa = null; this._zestaw(1);
  }
  /** Przeszkody i podlogi w metrach. W chlodni wszystko jest tyle razy wieksze, ile wynosi `skala`. */
  _zestaw(q) {
    this.skala = q; let z = this.zestawy.get(q); if (!z) {
      const U = this.U, k = this.kladki, met = m => { const o = { ...m, x: m.x / U, z: m.z / U, y0: m.y0 / U, y1: m.y1 / U }; if (m.r) o.r = m.r / U; else { o.hx = m.hx / U; o.hz = m.hz / U; } return o; }, kolo = o => o && { x: o.x / U, r: o.r / U };
      // W chlodni licza sie tylko jej wlasne pomosty: reszta elektrowni jest za plaszczem.
      const tu = l => (l ?? []).filter(m => (m.skala ?? 1) === q), z1 = q === 1 ? this.zewn : { mury: [], dachy: [] };
      z = { cale: z1.mury, dachy: z1.dachy, mury: [...z1.mury.filter(m => !m.dom), ...tu(k?.mury).map(met)], drabiny: tu(k?.drabiny).map(d => ({ ...d, x: d.x / U, z: d.z / U, y0: d.y0 / U, y1: d.y1 / U })), podlogi: tu(k?.podlogi).map(p => ({ gdy: p.gdy, x0: p.x0 / U, x1: p.x1 / U, z0: p.z0 / U, z1: p.z1 / U, y: p.y / U, dy: (p.dy ?? 0) / U, kolo: kolo(p.kolo), poza: kolo(p.poza) })) }; this.zestawy.set(q, z);
    }
    this.dachy = z.dachy; this.zestaw = z; this._mury();
  }
  /** W obudowie PWR wybuch zrywa kopule i dach hali, ale pomosty stoja, wiec gracz zostaje w srodku i oglada niebo przez dziure. Rozerwany RBMK jest ruina, ktora zwiedza sie tylko z zewnatrz. */
  get zburzona() { return this.skala === 1 && this.rozerwana; }
  _mury() {
    const w = this.ruina = this.zburzona, S = this.app.plant.S, z = this.zestaw, jest = q => !q.gdy || q.gdy(S); this.otwarte = this._klucz(); this.mury = w ? z.cale : z.mury.filter(jest); this.podlogi = w ? [] : z.podlogi.filter(jest); this.drabiny = w ? [] : z.drabiny.filter(jest);
  }
  /** Ktore z przejsc otwieranych przez stan modelu sa teraz otwarte. */
  _klucz() { const S = this.app.plant.S; return this.zestaw.drabiny.map(d => !d.gdy || d.gdy(S) ? 1 : 0).join(''); }

  // ---- Gdzie jest gracz ------------------------------------------------------------------------------------------
  _gdzie(p = this.sp.p) { const U = this.U, x = p.x * U, y = p.y * U, z = p.z * U; return this.kladki && !this.ruina ? this.kladki.strefy.find(s => (s.skala ?? 1) === this.skala && y >= s.y0 - 2 && y < s.y1 && (s.kolo ? Math.hypot(x - s.kolo.x, z) < s.kolo.r : x > s.x0 && x < s.x1 && z > s.z0 && z < s.z1)) ?? null : null; }
  get sala() { const s = this.strefa; return !s ? 'teren' : s.obudowa ? 'pompy' : s.dom ? s.dom.kind === 'hall' ? 'maszynownia' : 'reaktor' : s.sala ?? 'teren'; }
  get nazwa() { const s = this.strefa; return !s ? 'Na zewnątrz' : s.nazwa ?? (s.obudowa ? 'Obudowa reaktora' : s.dom.kind === 'hall' ? 'Hala turbin' : 'Hala paliwa'); }
  get tempo() { return this.strefa ? 1.9 : 2.6; }
  get krata() { return !!this.strefa && this.sp.p.y > 0.5; }
  /** Ustawia przekroj i widocznosc pomostow do miejsca, w ktorym stoi gracz. */
  _tryb(zaraz) {
    const s = this._gdzie(), p = this.app.plant, byla = this.strefa; if (s !== byla || zaraz) { this.strefa = s; if (zaraz || s?.nazwa !== byla?.nazwa || !s !== !byla || s?.dom !== byla?.dom) this.sp.hud.miejsce(); }
    p.spaceruj(s && !s.cale ? 'dom' : 'dwor', zaraz, !this.ruina, this.skala !== 1);
  }
  // ---- Miejsca -----------------------------------------------------------------------------------------------------
  lista() { return [...(this.ruina ? [] : this.miejsca.filter(m => !m.ukryte).map(m => ['teren', m.k, m.nazwa, m.grupa])), ['teren', 'drzwi', 'Przed wejściem', 'Na zewnątrz'], ['teren', 'brama', 'Widok na elektrownię', 'Na zewnątrz'], ...(this.ma('dach') ? [['teren', 'dach', 'Na dachu', 'Na zewnątrz']] : [])]; }
  stan(gdzie) {
    this._bryly(); if (gdzie === 'wejscie') gdzie = this.start[1]; const m = this.miejsca.find(q => q.k === gdzie), a = this.app, s = this.sp; this.wsp = null; if (!m || this.rozerwana && !m.skala) { this._zestaw(1); super.stan(m ? 'brama' : gdzie); this._tryb(true); return; }
    this._zestaw(m.skala ?? 1); const U = this.U; if (!this.on) { this.on = true; a.scene.visible = true; this.przed = a.plant.root.visible; } s.tu = 'teren'; s.pitch = m.pitch; s._stoi(V(m.x / U, m.y / U, m.z / U), m.yaw); a._mark(null); this._tryb(true); base.dom = this.strefa ? this.strefa.jasno ?? (this.strefa.cale ? 0 : 1) : 0;
  }
  koniec() { base.dom = 0; this.on = false; this.strefa = null; this.app.plant.spaceruj(null); }
  /** Polozenie razem z powiekszeniem i powrot do niego po zmianie wygladu. */
  zapis() { return [...this.sp.p.toArray(), this.skala]; }
  postaw([x, y, z, q = 1]) { this.wsp = null; if (q !== 1 && this.wieza) this._zestaw(this.wieza); this.sp.p.set(x, y, z); this._tryb(true); }

  // ---- Chodzenie ---------------------------------------------------------------------------------------------------
  _na(q, x, z) { if (x < q.x0 || x > q.x1 || z < q.z0 || z > q.z1 || q.kolo && Math.hypot(x - q.kolo.x, z) > q.kolo.r || q.poza && Math.hypot(x - q.poza.x, z) < q.poza.r) return null; return q.dy ? q.y + q.dy * (x - q.x0) / (q.x1 - q.x0) : q.y; }
  podloga(x, z, y, gora, dol) {
    let h = null; for (const q of this.podlogi) { if (q.y + Math.min(0, q.dy) > y + gora || q.y + Math.max(0, q.dy) < y - dol) continue; const w = this._na(q, x, z); if (w !== null && w <= y + gora && w >= y - dol && (h === null || w > h)) h = w; }
    if (h !== null) return h; const k = this.skala, t = k === 1 ? super.podloga(x, z, y, gora, dol) : this.app.world.kind === 'land' ? (this.app.world.floor(x / k, z / k) - 1.6) * k : 0; return t === null || y - t > Math.max(dol, 1.05) ? null : t;
  }
  wskaz(o, d, t0) {
    let best = null; for (const q of this.podlogi) {
      // Pochyla podloga to tez plaszczyzna: y = y0 + k (x - x0).
      const k = q.dy ? q.dy / (q.x1 - q.x0) : 0, v = d.y - k * d.x; if (v > -1e-4) continue; const t = (q.y + k * (o.x - q.x0) - o.y) / v; if (t < 0 || t > t0 || best && t > best.dal) continue; const x = o.x + d.x * t, z = o.z + d.z * t, h = this._na(q, x, z); if (h !== null) best = { p: V(x, h, z), dal: t };
    }
    const ziemia = this.strefa ? null : super.wskaz(o, d, best ? Math.min(t0, best.dal) : t0); return this._naDrabine(o, d, Math.min(t0, 14, (ziemia ?? best)?.dal ?? 1e9)) ?? ziemia ?? best;
  }

  // ---- Drabiny -----------------------------------------------------------------------------------------------------
  /** Gdzie staje sie przy drabinie: na dole przed nia, a na gorze krok za nia. */
  _przy(d, gora) { return gora ? V(d.x, d.y1, d.z - d.kier * 0.6) : V(d.x, d.y0, d.z + d.kier * 0.42); }
  /** Drabina, w ktora trafia promien z oka; liczy sie tylko ta, na ktora da sie wejsc z poziomu gracza. */
  _naDrabine(o, d, max) {
    let best = null; const y = this.sp.p.y; for (const q of this.drabiny) {
      const gora = Math.abs(y - q.y1) < 0.4; if (!gora && Math.abs(y - q.y0) > 0.4) continue; let a = 0, b = max; for (const [p, v, lo, hi] of [[o.x, d.x, q.x - 0.42, q.x + 0.42], [o.y, d.y, q.y0, q.y1 + 1.1], [o.z, d.z, q.z - 0.35, q.z + 0.35]]) { if (Math.abs(v) < 1e-9) { if (p < lo || p > hi) b = -1; continue; } const s = (lo - p) / v, t = (hi - p) / v; a = Math.max(a, Math.min(s, t)); b = Math.min(b, Math.max(s, t)); }
      if (a <= b && (!best || a < best.dal)) best = { p: this._przy(q, gora), dal: a, drabina: q };
    } return best;
  }
  /**
   * Wspinanie. Zaczyna sie, gdy gracz idzie prosto na drabine albo ja wskazal; oddaje `true`, dopoki trwa. Przytrzymany klawisz prowadzi dalej w te sama strone,
   * a potem W to w gore i S w dol. Po wskazaniu palcem gracz wchodzi sam do konca.
   */
  wspinaj(dt, w, zamiar) {
    const s = this.sp, k = s.klawisze, kl = (k.has('KeyW') || k.has('ArrowUp') ? 1 : 0) - (k.has('KeyS') || k.has('ArrowDown') ? 1 : 0); let W = this.wsp;
    if (!W) {
      const L = Math.hypot(w.x, w.z); if (!this.strefa || L < 0.05 && !zamiar?.drabina) return false; for (const d of this.drabiny) for (const gora of [false, true]) { const q = this._przy(d, gora), dx = s.p.x - q.x, dz = s.p.z - q.z, r = Math.hypot(dx, dz); if (Math.abs(s.p.y - q.y) > 0.35 || r > 0.6) continue; const chce = zamiar ? zamiar.drabina === d && r < 0.45 : w.z * d.kier * (gora ? 1 : -1) > 0.8 * L && Math.abs(dx) < 0.32; if (chce) W = this.wsp = { d, dir: gora ? -1 : 1, od: s.p.clone(), t: 0, auto: !!zamiar, trzyma: true, krok: 0, etap: 'chwyt' }; }
      if (!W) return false; s.idzie = s.patrzy = null; s.v.set(0, 0, 0);
    }
    const { d } = W, stopa = this._przy(d, false); W.t += dt; if (!s.vr) { const cel = d.kier > 0 ? 0 : Math.PI, kat = Math.atan2(Math.sin(cel - s.yaw), Math.cos(cel - s.yaw)); if (W.t < 0.9) s.yaw += kat * (1 - Math.exp(-dt * 7)); if (W.t < 0.6) s.pitch += ((W.dir > 0 ? 0.35 : -0.25) - s.pitch) * (1 - Math.exp(-dt * 5)); }
    if (W.etap === 'chwyt') { const u = Math.min(1, W.t / 0.35), y = W.dir > 0 ? d.y0 : d.y1; s.p.set(W.od.x + (stopa.x - W.od.x) * u, y, W.od.z + (stopa.z - W.od.z) * u); if (u >= 1) W.etap = 'szczeble'; }
    else if (W.etap === 'krok') { const u = Math.min(1, (W.t - W.t0) / 0.4), g = this._przy(d, true); s.p.set(g.x, d.y1, stopa.z + (g.z - stopa.z) * u); if (u >= 1) { s.v.set(0, 0, 0); this.wsp = null; } }
    else {
      const reka = s.vr ? -(w.z * d.kier) : 0, wola = s.vr ? Math.abs(reka) > 0.25 ? Math.sign(reka) : 0 : kl; if (W.auto && wola && !W.trzyma) W.auto = false; if (!wola) W.trzyma = false; else if (W.trzyma === false) W.dir = wola; const v = W.auto ? 1.9 : wola ? (k.has('ShiftLeft') || k.has('ShiftRight') ? 2.2 : 1.35) : 0;
      s.p.x = stopa.x; s.p.z = stopa.z; s.p.y = Math.min(d.y1, Math.max(d.y0, s.p.y + W.dir * v * dt)); s.szum.krok(v * dt * 1.4); s.hud.krok(v * dt); if (W.dir > 0 && s.p.y >= d.y1 - 1e-4) { W.etap = 'krok'; W.t0 = W.t; } else if (W.dir < 0 && s.p.y <= d.y0 + 1e-4) { s.v.set(0, 0, 0); this.wsp = null; }
    }
    s.cel = s.p.y; s.rece.przesuniety(); return true;
  }

  // ---- Klatka --------------------------------------------------------------------------------------------------------
  _wejscia(dt) {
    const s = this.sp; if (this.zburzona !== this.ruina) { const w = !!this.strefa; this._mury(); if (this.ruina && w && !this.wchodzi) { this.wchodzi = true; s.hud.uwaga(tr('Tej hali już nie ma. Zostały po niej ruiny, które widać z terenu.')); s.skocz('teren', 'brama').finally(() => { this.wchodzi = false; }); } }
    // Woda zalewa szyb albo cos innego zamyka podloge, na ktorej stoi gracz: wychodzi na gore.
    else if (this.otwarte !== this._klucz()) { this._mury(); if (!this.wchodzi && (this.wsp && !this.drabiny.includes(this.wsp.d) || !this.wsp && this.podloga(s.p.x, s.p.z, s.p.y, 0.45, 0.75) === null)) { this.wchodzi = true; s.hud.uwaga(tr('Szyb nad reaktorem zalewa woda, więc trzeba z niego wyjść.')); s.skocz('teren', 'szyb').finally(() => { this.wchodzi = false; }); } } this._tryb(false);
    if (this.wchodzi || this.ruina) return; const U = this.U; for (const b of this.kladki.wejscia) {
      if ((b.skala ?? 1) !== this.skala) continue; const dx = s.p.x - b.x / U, dy = s.p.y - b.y / U, z = (b.z / U - s.p.z) * b.dz; if (Math.abs(dy) > 1 || Math.abs(dx) > (b.pol ?? 18) / U) continue; if (b.do[0] !== 'teren' && z < 7 && s.plan[b.do[0]] && !s.sale.get(b.do[0])) s.sala(b.do[0]).catch(e => console.error(e));
      if (z < 0.7 && z > -1 && s.v.z * b.dz > 0.2) { this.wchodzi = true; s.szum.drzwi(); s.skocz(...b.do).finally(() => { this.wchodzi = false; }); return; }
    }
  }
  /** W chlodni widac szerzej, zeby basen i wylot zmiescily sie w jednym spojrzeniu. */
  kat(f) { return this.skala === 1 ? super.kat(f) : kat(f); }
  get metr() { return this.skala / this.app.plant.layout.unit; }
  tick(dt, frame) {
    const p = this.app.plant; if (this.kladki && (this.napisy?.dla !== p.c || this.napisy.jezyk !== isEnglish())) { const m = tablice(this.kladki.tablice); if (this.napisy?.m.parent) { p.wyrzuc(this.napisy.m); } if (this.wsk?.mesh.parent) p.wyrzuc(this.wsk.mesh); this.wsk = new Wskazniki(this.kladki.pulpity); this.napisy = { m, dla: p.c, jezyk: isEnglish() }; p.doklej(m); p.doklej(this.wsk.mesh); this.wsk.tick(0, p, this.sp.p, 1, true); } if (this.napisy) { const j = { day: 0.82, dusk: 0.6, night: 0.4 }[this.app.world.key] ?? 0.82; this.napisy.m.material.color.setScalar(j); this.wsk.mesh.material.color.setScalar(Math.max(0.62, j)); if (this.strefa) { const U = this.U; this.wsk.tick(dt, p, V().copy(this.sp.p).multiplyScalar(U), U); } }
    const jasno = this.strefa ? this.strefa.jasno ?? (this.strefa.cale ? 0 : 1) : 0; base.dom += (jasno - base.dom) * Math.min(1, dt * 2.5); super.tick(dt, frame);
  }
}
