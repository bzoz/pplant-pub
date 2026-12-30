// Spacer na zewnatrz: ta sama elektrownia co w widoku z lotu ptaka, tylko w skali 1:1 i z wysokosci oczu. Polozenie gracza jest tu w metrach od srodka rysunku.
import * as THREE from 'three';
const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), UP = V(0, 1, 0), OKO = 1.68;

export class Teren {
  constructor(spacer) { this.sp = spacer; this.app = spacer.app; this.mury = []; this.dachy = []; this.on = false; }
  /** Budynki i wieksze urzadzenia jako przeszkody, a dachy jako podlogi. Liczy sie raz na elektrownie. */
  _bryly() {
    const { c, layout } = this.app.plant, U = layout.unit; if (this.dla === c) return; this.dla = c; this.mury = []; this.dachy = []; const box = (x0, x1, z0, z1, y1) => { const q = { x: (x0 + x1) / 2 / U, z: (z0 + z1) / 2 / U, hx: (x1 - x0) / 2 / U, hz: (z1 - z0) / 2 / U, c: 1, s: 0, y0: -20, y1: y1 / U }; this.mury.push(q); this.dachy.push(q); };
    for (const h of c.houses) if (!h.low) box(h.x0, h.x1, -h.D, h.D, h.top); for (const i of c.M.items) { const hw = i.hw ?? (i.x1 - i.x0) / 2, cx = i.cx ?? (i.x0 + i.x1) / 2; if (i.kind === 'containment' && !c.houses.some(h => cx > h.x0 && cx < h.x1 && i.y1 <= h.top + 10)) this.mury.push({ x: cx / U, z: 0, r: (hw + 14) / U, y0: -20, y1: i.y1 / U }); if (i.kind === 'tower') this.mury.push({ x: cx / U, z: 0, r: hw / U, y0: -20, y1: i.y1 / U }); }
  }
  get brama() { const { c, layout } = this.app.plant, U = layout.unit, h = c.houses.find(q => q.kind === 'hall') ?? c.houses[0]; const x = h ? (h.x0 + (h.x1 - h.x0) * 0.8) / U : this.app.middle.x / U, z = h ? h.D / U : 12; return { x, z, h }; }
  ma(co) { return co !== 'dach' || !!this.brama.h; }
  /** `gdzie`: 'prog' (tuz za drzwiami hali), 'drzwi' (przed hala, twarza do niej), 'brama' (dalej, z widokiem na calosc) albo 'dach'. */
  stan(gdzie) {
    const a = this.app, s = this.sp; this._bryly(); if (!this.on) { this.on = true; a.scene.visible = true; this.przed = a.plant.root.visible; } s.tu = 'teren'; const { x, z, h } = this.brama, U = a.plant.layout.unit, mid = a.middle.x / U, wys = (x, z) => a.world.floor(x, z) - 1.6;
    const p = gdzie === 'dach' && h ? V((h.x0 + h.x1) / 2 / U, h.top / U + 0.1, h.D / U - 2) : gdzie === 'brama' ? V(mid + 8, 0, Math.max(z + 34, a.plant.size.x / U * 0.42))  : gdzie === 'drzwi' ? V(x + 4, 0, z + 13) : V(x, 0, z + 2.2); if (gdzie !== 'dach' || !h) p.y = wys(p.x, p.z); const cel = gdzie === 'brama' ? V(mid, 0, 0) : gdzie === 'drzwi' ? V(x - 3, 0, z) : V(p.x, 0, p.z + 10), yaw = Math.atan2(p.x - cel.x, p.z - cel.z); s.pitch = gdzie === 'brama' ? 0.12 : gdzie === 'drzwi' ? 0.16 : gdzie === 'dach' ? -0.08 : 0; s._stoi(p, yaw); a.plant.all(false); a._mark(null);
  }
  koniec() { this.on = false; }
  podloga(x, z, y, gora, dol) { let h = this.app.world.kind === 'land' ? this.app.world.floor(x, z) - 1.6 : 0; for (const q of this.dachy) if (Math.abs(x - q.x) < q.hx && Math.abs(z - q.z) < q.hz && y > q.y1 - 1.2) h = Math.max(h, q.y1); return y - h > 1.6 && y > h + dol ? null : h; }
  wskaz(o, d, t0) { let t = 0; for (let i = 0; i < 160; i++) { const s = 0.4 + t * 0.02; t += s; if (t > Math.min(t0, 120)) return null; const x = o.x + d.x * t, z = o.z + d.z * t, y = o.y + d.y * t, h = this.podloga(x, z, this.sp.p.y + 0.1, 3, 6); if (h !== null && y <= h) return { p: V(x, h, z), dal: t }; } return null; }
  tick(dt, frame) {
    const a = this.app, s = this.sp, r = a.plant.root, k = 1 / a.plant.layout.unit, c = a.camera; a.plant.tick(dt, s.vr ? 1 : 3); a._bladeTick(dt); a.blade.visible = a.knob.visible = false;
    // Wejscie do hali: wystarczy podejsc do jej drzwi.
    const b = this.brama, blisko = b.h && Math.abs(s.p.x - b.x) < 1.4 && s.p.z - b.z < 0.55 && s.p.z > b.z - 0.5 && s.p.y < 3; if (blisko && !this.wchodzi && !s.wrak('maszynownia') && s.v.z < -0.2) { this.wchodzi = true; s.skocz('korytarz', 'wejscie').finally(() => { this.wchodzi = false; }); }
    if (s.vr) { s.rece.teren(r, k); } else { r.scale.setScalar(k); r.rotation.set(0, 0, 0); r.position.set(0, 0, 0); const f = a.field; c.position.set(s.p.x, s.p.y + OKO, s.p.z); c.rotation.order = 'YXZ'; c.rotation.set(s.pitch, s.yaw, 0); c.near = 0.12; c.far = 14000; c.fov = f.w < f.h ? 78 : 62; c.aspect = f.w / f.h; c.clearViewOffset(); c.updateProjectionMatrix(); } r.updateMatrixWorld(true);
    a.plant.aim(); s.skutki.poza(); s.szum.tick(dt); s.szum.alarm(dt, s.skutki); s.hud.tick(dt); if (a.plant.cold) a.plant.warm(() => s.renderer.render(a.scene, c)); s.renderer.render(a.scene, c); const i = s.renderer.info.render; a.load = { calls: i.calls, triangles: i.triangles };
  }
}
