// Sala zbudowana poza `Forma`: nastawnia z `sterownia.js`. Ma ten sam wyglad zewnetrzny co `Pokoj`, wiec spacer nie widzi roznicy.
import * as THREE from 'three';
import { tier } from '../tier.js';
import { Pokoj } from './pokoj.js';
import { luz, trasa } from './trasa.js';
import { K } from '../styl.js';
const OKO = 1.68;

export class Obcy {
  /** Prawdziwa nastawnia, a gdy nie da sie jej wczytac, mala nastawnia pomocnicza z zegarami. */
  static async wczytaj(spacer, q, kind) {
    try {
      const m = await import('../sterownia.js'); if (m.hasRoom && !m.hasRoom(kind)) throw null; const app = spacer.app, order = { scram: () => app.scram(), setPower: v => app.setPower(v), again: () => app.again(), fault: k => app.fault(k), setPace: v => app.setPace(v) };
      return new Obcy(spacer, q, await m.sterownia({ THREE, kind, order, quality: tier.light ? 'lite' : 'full', sound: app.sound }));
    } catch (e) { if (e && !/sterownia|import|fetch/i.test(e.message ?? '')) console.error(e); const z = await import(`./${q.plik}.js`), p = await new Pokoj(spacer.renderer, 'sterownia', z[q.fn], q.o, { mapa: q.mapa, dane: spacer.dane }).wczytaj(), d = p.d.drzwi.korytarz; if (q.wyjscie && d) p.d.przejscia = [{ pos: d.pos, n: d.n, do: q.wyjscie }]; return p; }
  }
  constructor(spacer, q, s) {
    this.styl = !!K; this.s = s; this.sp = spacer; this.app = spacer.app; this.root = new THREE.Group(); this.root.matrixAutoUpdate = false; this.root.add(s.group); this.ready = true; const p = s.spawn.pos, D = s.door, n = new THREE.Vector3(0, 0, -1).applyAxisAngle(new THREE.Vector3(0, 1, 0), D.yaw);
    this.d = { drzwi: { korytarz: { pos: D.pos.toArray(), n: n.toArray(), w: D.width, h: D.height } }, miejsca: { wejscie: { pos: p.toArray(), yaw: s.spawn.yaw } }, przejscia: q.wyjscie ? [{ pos: D.pos.toArray(), n: n.toArray(), do: q.wyjscie }] : [] }; this.podlogi = [{ x: D.pos.x + n.x * 30, z: D.pos.z + n.z * 30, hx: Math.abs(n.x) > 0.5 ? 30 : 60, hz: Math.abs(n.x) > 0.5 ? 60 : 30, c: 1, s: 0, y: 0, dy: 0 }];
    this.mury = s.colliders.map(b => ({ x: (b.min.x + b.max.x) / 2, z: (b.min.z + b.max.z) / 2, hx: (b.max.x - b.min.x) / 2, hz: (b.max.z - b.min.z) / 2, c: 1, s: 0, y0: b.min.y, y1: b.max.y })); this.ray = new THREE.Raycaster();
    // Dwa pulpity, przy ktorych jest co nacisnac: moc zadana ze SCRAM i stanowisko instruktora.
    for (const [m, id] of [['reaktor', 'power'], ['instruktor', 'fault']]) { const w = s.hits.filter(q => q.act?.id === id).sort((a, b) => Math.abs(a.place.o[1] - 1) - Math.abs(b.place.o[1] - 1)), l = w.filter(q => Math.hypot(...q.place.o.map((v, k) => v - w[0].place.o[k])) < 0.7); if (!l.length) continue; const pos = [0, 1, 2].map(k => l.reduce((a, q) => a + q.place.o[k], 0) / l.length), c = this.podejscie(pos, l[0].place.z); if (c) { this.d.miejsca[m] = c; if (id === 'power') c.pitch -= 0.08; } }
  }
  /** Gdzie stanac przed przyrzadem i jak patrzec: najblizsze wolne miejsce przed plyta. */
  podejscie(o, n) {
    const L = Math.hypot(n[0], n[2]); if (L < 0.05) return null; const x = n[0] / L, z = n[2] / L; let best = null, ile = 9; for (const w of [0, 0.15, -0.15, 0.3, -0.3, 0.45, -0.45, 0.6, -0.6]) for (let d = 0.5; d < 2.2; d += 0.04) { const cena = d + 0.95 * Math.abs(w); if (cena >= ile) break; const p = [o[0] + x * d + z * w, 0, o[2] + z * d - x * w]; if (luz(this.mury, p[0], p[2], 0) < 0.31) continue; const dx = o[0] - p[0], dz = o[2] - p[2]; ile = cena; best = { pos: p, nad: o, yaw: Math.atan2(-dx, -dz), pitch: Math.atan2(o[1] - OKO, Math.hypot(dx, dz)) }; break; } return best;
  }
  /** Przyrzad na koncu promienia takze z drugiego konca sali: {q, dal, pos, n, act}. */
  szukaj(o, d) { this._promien(o, d, 14); return this.s.find(this.ray); }
  /** Droga po podlodze do miejsca `b` ([x, 0, z]). */
  trasa(a, b) { return trasa(this.mury, [a.x, a.z], [b[0], b[2]], 0); }
  /** Obwodki na tym, co dziala. */
  pokaz(s = 10) { this.s.show(s); }
  _promien(o, d, far) { this.root.updateWorldMatrix(true, true); this.ray.set(o.clone().applyMatrix4(this.root.matrixWorld), d.clone().transformDirection(this.root.matrixWorld)); this.ray.far = far; }
  /** Promien w ukladzie sali; `raycaster` pracuje w swiecie, wiec przechodzi przez jej macierz. */
  celuj(o, d) { this.podSpodem = this.pick(o, d); return !!this.podSpodem; }
  /** Palec w goglach (polozenie w swiecie): przyrzad pod nim z `act()`, tak jak z `pick`. */
  dotknij(p) { this.root.updateWorldMatrix(true, true); return this.s.touch(p); }
  pick(o, d) { this._promien(o, d, 4); return this.s.pick(this.ray); }
  ustaw(m) { this.root.matrix.copy(m); this.root.matrixWorldNeedsUpdate = true; }
  zyj(S, dt, plant, w) { if (!this.byl && this.sp.tu === this.klucz && S[1] >= 0) { this.byl = true; this.pokaz(10); } this.s.shock(w?.lampa ?? 1, w?.drzy ?? 0); this.s.update(plant, dt); }
  /** Tuz przed rysowaniem: ktore przyrzady widac. W goglach jest to kamera z poprzedniej klatki, wspolna dla obu oczu. */
  licz() { const { renderer: r, kamera } = this.sp, c = r.xr.isPresenting ? r.xr.getCamera() : kamera; if (c === kamera) { kamera.updateMatrixWorld(); } else if (!c.cameras?.length || !(c.projectionMatrix.elements[0] > 0)) return; this.s.view(c); }
  dispose() { this.s.dispose(); }
}
