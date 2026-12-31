// Spacer na zewnatrz: ta sama elektrownia co w widoku z lotu ptaka, tylko w skali 1:1 i z wysokosci oczu. Polozenie gracza jest tu w metrach od srodka rysunku.
import * as THREE from 'three';
import { rysuj } from '../styl.js';
const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), UP = V(0, 1, 0), OKO = 1.68, KAT = f => f.w < f.h ? 78 : 62;

export class Teren {
  constructor(spacer) { this.sp = spacer; this.app = spacer.app; this.mury = []; this.dachy = []; this.on = false; }
  /** Budynki i wieksze urzadzenia jako przeszkody, a dachy jako podlogi. Liczy sie raz na elektrownie. */
  _bryly() {
    const { c, layout } = this.app.plant, U = layout.unit; if (this.dla === c) return; this.dla = c; this.mury = []; this.dachy = []; const box = (x0, x1, z0, z1, y1) => { const q = { x: (x0 + x1) / 2 / U, z: (z0 + z1) / 2 / U, hx: (x1 - x0) / 2 / U, hz: (z1 - z0) / 2 / U, c: 1, s: 0, y0: -20, y1: y1 / U }; this.mury.push(q); this.dachy.push(q); };
    for (const h of c.houses) if (!h.low) { box(h.x0, h.x1, -h.D, h.D, h.top); this.mury.at(-1).dom = 1; } for (const i of c.M.items) { const hw = i.hw ?? (i.x1 - i.x0) / 2, cx = i.cx ?? (i.x0 + i.x1) / 2; if (i.kind === 'containment' && !c.houses.some(h => cx > h.x0 && cx < h.x1 && i.y1 <= h.top + 10)) this.mury.push({ x: cx / U, z: 0, r: (hw + 14) / U, y0: -20, y1: i.y1 / U, dom: 1 }); if (i.kind === 'tower') this.mury.push({ x: cx / U, z: 0, r: hw / U, y0: -20, y1: i.y1 / U }); }
    // Biurowiec i magazyn za elektrownia oraz centrale wentylacyjne na wszystkich dachach.
    const sprzet = (x0, z0, x1, z1, y0, y1) => this.mury.push({ x: (x0 + x1) / 2, z: (z0 + z1) / 2, hx: (x1 - x0) / 2, hz: (z1 - z0) / 2, c: 1, s: 0, y0, y1 });
    for (const h of c.houses) for (let k = 0; k < (h.fans?.length ?? 0); k += 2) { const [x, , z] = h.fans[k]; sprzet((x - 12) / U, (z - 14) / U, (x + 28) / U, (z + 14) / U, h.top / U, h.top / U + 1); }
    for (const r of c.site?.roofs ?? []) { box(r.x0 * U, r.x1 * U, r.z0 * U, r.z1 * U, r.h * U); for (const [x0, z0, x1, z1, y1] of r.units) sprzet(x0, z0, x1, z1, r.h, y1); }
  }
  /**
   * Skad z dachu najlepiej widac: narozniki dachow obok elektrowni i samej elektrowni. Wygrywa ten, z ktorego w jednym kadrze miesci sie nieprzyslonieta
   * chlodnia i jak najwiecej budynkow. Oddaje miejsce, kierunek i pochylenie.
   */
  _taras() {
    const { c, layout } = this.app.plant, U = layout.unit, D = 1.3, pole = this.app.field, KADR = this.sp.vr ? 1.45 : Math.min(1.5, 1.88 * Math.atan(Math.tan(KAT(pole) * Math.PI / 360) * pole.w / pole.h)), domy = c.houses.filter(h => !h.low).map(h => ({ x0: h.x0 / U, x1: h.x1 / U, z0: -h.D / U, z1: h.D / U, y: h.top / U })), kola = c.M.items.filter(i => i.kind === 'tower' || i.kind === 'containment' && !c.boxed).map(i => ({ x: i.cx / U, r: i.hw / U, y: i.y1 / U, wieza: i.kind === 'tower' }));
    const dachy = [...(c.site?.roofs ?? []).map(r => ({ ...r, y: r.h })), ...domy], norm = a => Math.atan2(Math.sin(a), Math.cos(a)); let best = null;
    const mija = (p, q, d) => { let a = 0, b = 1; for (const [o, k, lo, hi] of [[p.x, q[0] - p.x, d.x0, d.x1], [p.z, q[1] - p.z, d.z0, d.z1]]) { if (Math.abs(k) < 1e-6) { if (o < lo || o > hi) return true; continue; } const s = (lo - o) / k, t = (hi - o) / k; a = Math.max(a, Math.min(s, t)); b = Math.min(b, Math.max(s, t)); } return a >= b; };
    for (const d of dachy) for (const e of [0, 1]) for (const f of [0, 1]) {
      const p = V(e ? d.x1 - D : d.x0 + D, d.y, f ? d.z1 - D : d.z0 + D), oko = d.y + OKO, w = [], pkt = (x, z, y, waga) => w.push({ a: Math.atan2(p.x - x, p.z - z), h: Math.atan2(y - oko, Math.max(1, Math.hypot(p.x - x, p.z - z))), waga });
      let widac = 0; for (const k of kola) { const n = [-1, 0, 1].filter(s => { const l = Math.hypot(p.x - k.x, p.z), x = k.x + s * k.r * p.z / l, z = -s * k.r * (p.x - k.x) / l, ok = domy.every(o => o !== d && mija(p, [x, z], o)); if (ok) pkt(x, z, k.y, k.wieza ? 3 : 1); return ok; }).length; widac += n * (k.wieza ? 1 : 0.4); }
      for (const o of domy) if (o !== d) for (const x of [o.x0, o.x1]) for (const z of [o.z0, o.z1]) if (domy.every(q => q === o || q === d || mija(p, [x, z], q))) pkt(x, z, o.y, 1); if (!w.length) continue;
      // Okno o szerokosci kadru przesuwane po katach: liczy sie to, co naraz widac, a na srodek trafia srodek tego, co sie zmiescilo.
      for (const s of w) { const in_ = w.map(q => ({ ...q, k: norm(q.a - s.a) })).filter(q => q.k >= -1e-6 && q.k <= KADR), suma = in_.reduce((n, q) => n + q.waga, 0) + 0.3 * widac, konce = Math.max(...in_.map(q => q.k)), gora = Math.max(...in_.map(q => q.h)), miara = suma + 0.8 * konce / KADR - 6 * Math.max(0, gora - 0.75); if (!best || miara > best.miara) best = { miara, p, yaw: s.a + konce / 2, pitch: Math.min(0.32, Math.max(-0.12, gora - 0.44)) }; }
    }
    return best;
  }
  get brama() { const { c, layout } = this.app.plant, U = layout.unit, h = c.houses.find(q => q.kind === 'hall') ?? c.houses[0]; const x = h ? (h.x0 + (h.x1 - h.x0) * 0.8) / U : this.app.middle.x / U, z = h ? h.D / U : 12; return { x, z, h }; }
  /** Drugie drzwi: z tylu, na koncu korytarza, przy podjezdzie do hali od strony reaktora. */
  get tyl() { const { c, layout } = this.app.plant, U = layout.unit, t = c.tyl; return t ? { x: t.x / U, z: t.z / U, h: true } : { x: this.brama.x, z: -12 }; }
  ma(co) { return co !== 'dach' || !!this.brama.h; }
  /** `gdzie`: 'prog' (tuz za drzwiami hali), 'tyl' (tuz za drzwiami na koncu korytarza), 'drzwi' (przed hala, twarza do niej), 'brama' (dalej, z widokiem na calosc) albo 'dach' (z widokiem na elektrownie i chlodnie). */
  stan(gdzie) {
    const a = this.app, s = this.sp; this._bryly(); if (!this.on) { this.on = true; a.scene.visible = true; this.przed = a.plant.root.visible; } s.tu = 'teren'; const { x, z, h } = this.brama, U = a.plant.layout.unit, taras = gdzie === 'dach' && h ? this._taras() : null, mid = a.middle.x / U, wys = (x, z) => a.world.floor(x, z) - 1.6;
    const t = gdzie === 'tyl' ? this.tyl : null, p = taras ? taras.p.clone() : t ? V(t.x, 0, t.z - 2.2) : gdzie === 'brama' ? V(mid + 8, 0, Math.max(z + 34, a.plant.size.x / U * 0.42))  : gdzie === 'drzwi' ? V(x + 4, 0, z + 13) : V(x, 0, z + 2.2); if (!taras) p.y = wys(p.x, p.z); const cel = gdzie === 'brama' ? V(mid, 0, 0) : gdzie === 'drzwi' ? V(x - 3, 0, z) : V(p.x, 0, p.z + (t ? -10 : 10)), yaw = taras ? taras.yaw : Math.atan2(p.x - cel.x, p.z - cel.z); s.pitch = gdzie === 'brama' ? 0.12 : gdzie === 'drzwi' ? 0.16 : taras ? taras.pitch : 0; s._stoi(p, yaw); a.plant.all(false); a._mark(null);
  }
  kat(f) { return KAT(f); }
  koniec() { this.on = false; }
  podloga(x, z, y, gora, dol) { let h = this.app.world.kind === 'land' ? this.app.world.floor(x, z) - 1.6 : 0; for (const q of this.dachy) if (Math.abs(x - q.x) < q.hx && Math.abs(z - q.z) < q.hz && y > q.y1 - 1.2) h = Math.max(h, q.y1); return y - h > 1.6 && y > h + dol ? null : h; }
  wskaz(o, d, t0) { let t = 0; for (let i = 0; i < 160; i++) { const s = 0.4 + t * 0.02; t += s; if (t > Math.min(t0, 120)) return null; const x = o.x + d.x * t, z = o.z + d.z * t, y = o.y + d.y * t, h = this.podloga(x, z, this.sp.p.y + 0.1, 3, 6); if (h !== null && y <= h) return { p: V(x, h, z), dal: t }; } return null; }
  /** Tempo chodzenia pod golym niebem i ile jednostek obrazu ma jednostka rysunku. */
  get tempo() { return 1.6; }
  get metr() { return 1 / this.app.plant.layout.unit; }
  /** Wejscie: wystarczy podejsc do drzwi. Z przodu wchodzi sie prosto do hali turbin, z tylu do korytarza. */
  _wejscia() {
    const s = this.sp;
    for (const [b, e, cel] of [[this.brama, 1, s.plan?.maszynownia ? ['maszynownia', 'brama'] : ['korytarz', 'wejscie']], [this.tyl, -1, ['korytarz', 'wejscie']]]) { const g = (s.p.z - b.z) * e, blisko = b.h && Math.abs(s.p.x - b.x) < 1.4 && g < 0.55 && g > -0.5 && s.p.y < 3; if (blisko && !this.wchodzi && s.v.z * e < -0.2) { this.wchodzi = true; s.skocz(...cel).finally(() => { this.wchodzi = false; }); } }
  }
  tick(dt, frame) {
    const a = this.app, s = this.sp, r = a.plant.root, k = this.metr, c = a.camera; a.plant.tick(dt, s.vr ? 1 : 3); a._bladeTick(dt); a.blade.visible = a.knob.visible = false; this._wejscia(dt);
    if (s.vr) { s.rece.teren(r, k); } else { r.scale.setScalar(k); r.rotation.set(0, 0, 0); r.position.set(0, 0, 0); const f = a.field; c.position.set(s.p.x, s.p.y + OKO, s.p.z); c.rotation.order = 'YXZ'; c.rotation.set(s.pitch, s.yaw, 0); c.near = 0.12; c.far = 14000; c.fov = this.kat(f); c.aspect = f.w / f.h; c.clearViewOffset(); c.updateProjectionMatrix(); } r.updateMatrixWorld(true);
    a.plant.aim(); s.skutki.poza(); s.szum.tick(dt); s.szum.alarm(dt, s.skutki); s.hud.tick(dt); if (a.plant.cold) a.plant.warm(() => rysuj(s.renderer, a.scene, c)); rysuj(s.renderer, a.scene, c); const i = s.renderer.info.render; a.load = { calls: i.calls, triangles: i.triangles };
  }
}
