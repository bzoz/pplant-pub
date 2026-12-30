// Sala zbudowana poza `Forma`: nastawnia z `sterownia.js`. Ma ten sam wyglad zewnetrzny co `Pokoj`, wiec spacer nie widzi roznicy.
import * as THREE from 'three';
import { tier } from '../tier.js';
import { Pokoj } from './pokoj.js';

export class Obcy {
  /** Prawdziwa nastawnia, a gdy nie da sie jej wczytac, mala nastawnia pomocnicza z zegarami. */
  static async wczytaj(spacer, q, kind) {
    try {
      const m = await import('../sterownia.js'); if (m.hasRoom && !m.hasRoom(kind)) throw null; const app = spacer.app, order = { scram: () => app.scram(), setPower: v => app.setPower(v), again: () => app.again(), fault: k => app.fault(k), setPace: v => app.setPace(v) };
      return new Obcy(spacer, q, await m.sterownia({ THREE, kind, order, quality: tier.light ? 'lite' : 'full', sound: app.sound }));
    } catch (e) { if (e && !/sterownia|import|fetch/i.test(e.message ?? '')) console.error(e); const z = await import(`./${q.plik}.js`); return new Pokoj(spacer.renderer, 'sterownia', z[q.fn], q.o, { mapa: q.mapa, dane: spacer.dane }).wczytaj(); }
  }
  constructor(spacer, q, s) {
    this.s = s; this.app = spacer.app; this.root = new THREE.Group(); this.root.matrixAutoUpdate = false; this.root.add(s.group); this.ready = true; const p = s.spawn.pos, D = s.door, n = new THREE.Vector3(0, 0, -1).applyAxisAngle(new THREE.Vector3(0, 1, 0), D.yaw);
    this.d = { drzwi: { korytarz: { pos: D.pos.toArray(), n: n.toArray(), w: D.width, h: D.height } }, miejsca: { wejscie: { pos: p.toArray(), yaw: s.spawn.yaw } }, przejscia: q.wyjscie ? [{ pos: D.pos.toArray(), n: n.toArray(), do: q.wyjscie }] : [] }; this.podlogi = [{ x: D.pos.x + n.x * 30, z: D.pos.z + n.z * 30, hx: Math.abs(n.x) > 0.5 ? 30 : 60, hz: Math.abs(n.x) > 0.5 ? 60 : 30, c: 1, s: 0, y: 0, dy: 0 }];
    this.mury = s.colliders.map(b => ({ x: (b.min.x + b.max.x) / 2, z: (b.min.z + b.max.z) / 2, hx: (b.max.x - b.min.x) / 2, hz: (b.max.z - b.min.z) / 2, c: 1, s: 0, y0: b.min.y, y1: b.max.y })); this.ray = new THREE.Raycaster();
  }
  /** Promien w ukladzie sali; `raycaster` pracuje w swiecie, wiec przechodzi przez jej macierz. */
  celuj(o, d) { this.podSpodem = this.pick(o, d); return !!this.podSpodem; }
  /** Palec w goglach (polozenie w swiecie): przyrzad pod nim z `act()`, tak jak z `pick`. */
  dotknij(p) { this.root.updateWorldMatrix(true, true); return this.s.touch(p); }
  pick(o, d) { this.root.updateWorldMatrix(true, true); this.ray.set(o.clone().applyMatrix4(this.root.matrixWorld), d.clone().transformDirection(this.root.matrixWorld)); this.ray.far = 4; return this.s.pick(this.ray); }
  ustaw(m) { this.root.matrix.copy(m); this.root.matrixWorldNeedsUpdate = true; }
  zyj(S, dt, plant) { this.s.update(plant, dt); }
  licz() {}
  dispose() { this.s.dispose(); }
}
