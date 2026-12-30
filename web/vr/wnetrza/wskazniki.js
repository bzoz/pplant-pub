// Tablice przy urzadzeniach: nazwa i liczby z modelu, takie same jak na schemacie. Wszystkie leza na jednym obrazku i w jednej siatce; od nowa rysuja sie tylko
// te, ktorych liczby sie zmienily, i tylko w poblizu gracza.
import * as THREE from 'three';
import { tier } from '../tier.js';
import { tr } from '../words.js';

const TLO = '#101a28', RAMKA = '#5d7489', NAZWA = '#ffffff', OPIS = '#a9bccd', LICZBA = '#ffffff', ZASIEG = 26;
export class Wskazniki {
  constructor(lista) {
    const S = this.S = tier.light ? 5 : 8, w = this.w = 44 * S, h = this.h = 17.5 * S, kol = this.kol = Math.floor(2048 / w), c = this.c = document.createElement('canvas'); this.lista = lista; this.bylo = lista.map(() => null); this.czas = 0; c.width = THREE.MathUtils.ceilPowerOfTwo(Math.min(kol, lista.length) * w); c.height = THREE.MathUtils.ceilPowerOfTwo(Math.ceil(lista.length / kol) * h); this.g = c.getContext('2d');
    const P = [], U = [], I = []; lista.forEach((t, k) => { const x = (k % kol) * w, y = Math.floor(k / kol) * h, b = P.length / 3, C = Math.cos(t.yaw ?? 0), Z = Math.sin(t.yaw ?? 0); for (const [a, d] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) { P.push(t.x + C * a * t.w / 2, t.y + d * t.h / 2, t.z - Z * a * t.w / 2); U.push((x + (a + 1) / 2 * w) / c.width, 1 - (y + (1 - d) / 2 * h) / c.height); } I.push(b, b + 1, b + 2, b, b + 2, b + 3); });
    const G = new THREE.BufferGeometry(); G.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); G.setAttribute('uv', new THREE.Float32BufferAttribute(U, 2)); G.setIndex(I); const map = this.map = new THREE.CanvasTexture(c); map.colorSpace = THREE.SRGBColorSpace; map.anisotropy = 4; this.mesh = new THREE.Mesh(G, new THREE.MeshBasicMaterial({ map, side: THREE.DoubleSide })); this.mesh.material.addEventListener('dispose', () => map.dispose());
  }
  /** `p`: gdzie stoi gracz, w jednostkach rysunku. */
  tick(dt, plant, p, U, zaraz = false) {
    if ((this.czas -= dt) > 0 && !zaraz) return; this.czas = 0.6; let zmiana = false;
    this.lista.forEach((t, k) => {
      if (this.bylo[k] !== null && !zaraz && Math.hypot(t.x - p.x, t.y - p.y, t.z - p.z) > ZASIEG * U) return; const q = JSON.parse(plant.model.info(t.id) ?? '{}'), rows = (q.rows ?? []).slice(0, 3), nazwa = q.name || tr(t.nazwa), klucz = nazwa + JSON.stringify(rows); if (klucz === this.bylo[k]) return; this.bylo[k] = klucz; zmiana = true; this._rysuj(k, nazwa, rows);
    }); if (zmiana) this.map.needsUpdate = true;
  }
  _rysuj(k, nazwa, rows) {
    const { g, S, w, h } = this, x = (k % this.kol) * w, y = Math.floor(k / this.kol) * h, pismo = (t, px, waga, max) => { g.font = `${waga} ${px}px Barlow, system-ui, sans-serif`; const m = g.measureText(t).width; if (m > max) g.font = `${waga} ${px * max / m}px Barlow, system-ui, sans-serif`; }; g.fillStyle = TLO; g.fillRect(x, y, w, h); g.strokeStyle = RAMKA; g.lineWidth = 0.5 * S; g.strokeRect(x + 0.35 * S, y + 0.35 * S, w - 0.7 * S, h - 0.7 * S); g.textBaseline = 'middle';
    const n = rows.length; g.fillStyle = NAZWA; g.textAlign = 'center'; if (!n) { pismo(nazwa, 6 * S, 600, w - 4 * S); g.fillText(nazwa, x + w / 2, y + h / 2); return; } pismo(nazwa, 4.2 * S, 600, w - 4 * S); g.fillText(nazwa, x + w / 2, y + 3.2 * S); g.fillStyle = RAMKA; g.fillRect(x + 2 * S, y + 5.6 * S, w - 4 * S, 0.25 * S);
    const e = (17 - 6) / n; rows.forEach(([a, b], j) => { const Y = y + (6 + e * (j + 0.5)) * S, px = Math.min(n > 1 ? 4 : 6.5, e * 1.05) * S; g.textAlign = 'right'; g.fillStyle = LICZBA; pismo(b, px, 600, w * 0.52); const L = g.measureText(b).width; g.fillText(b, x + w - 2 * S, Y); g.textAlign = 'left'; g.fillStyle = OPIS; pismo(a, 2.9 * S, 500, w - L - 6 * S); g.fillText(a, x + 2 * S, Y); });
  }
}
