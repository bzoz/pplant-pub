// Ktore kawalki makiety rysowac i jak dokladnie. Cel to staly budzet trojkatow, takze gdy ktos wsadzi glowe do srodka.
import * as THREE from 'three';
import { shared } from './look.js';
import { GROUP } from './solid.js';

/** Trojkaty nieruchomej makiety na jedno oko: tyle, zeby dwoje oczu, cien i reszta sali zmiescily sie w pol miliona. Dla ekranu mowi to `tier.js`.
 * Samodzielne gogle maja 140 tysiecy na caly obraz: `gogle` to wszystko poza swiatlem, ktore dolicza sie w tle, a makieta dostaje to, co zostanie (`Sito.budzet`). */
export const LIMIT = { xr: 140000, gogle: 124000 };
const NEAR = 1.15, FAR = 0.95, THIN = 0.3;

/** Siatka rysowana jednym wywolaniem z lista zakresow (`WEBGL_multi_draw`); three umie to dla swoich `BatchedMesh`. */
export function many(mesh, count) {
  Object.assign(mesh, { isBatchedMesh: true, _multiDrawStarts: new Int32Array(count), _multiDrawCounts: new Int32Array(count), _multiDrawCount: 0, _multiDrawInstances: null, _colorsTexture: null, _matricesTexture: null, _indirectTexture: null });
  return mesh;
}
/** Dopisuje zakres trojkatow; `krok` to 12 bajtow indeksu albo 3 wierzcholki, gdy siatka indeksu nie ma. */
export const put = (mesh, at, n, krok = 12) => {
  if (!n) return; const k = mesh._multiDrawCount, S = mesh._multiDrawStarts, C = mesh._multiDrawCounts;
  // Sasiednie zakresy lacza sie w jeden.
  if (k && S[k - 1] + krok / 3 * C[k - 1] === krok * at) { C[k - 1] += 3 * n; return; }
  S[k] = krok * at; C[k] = 3 * n; mesh._multiDrawCount++;
};

export class Chunks {
  constructor(list) { this.list = list; list.forEach(q => { q.box = new THREE.Box3(new THREE.Vector3(...q.lo), new THREE.Vector3(...q.hi)); q.fine = false; }); this.f = new THREE.Frustum(); this.m = new THREE.Matrix4(); this.eye = new THREE.Vector3(); this.size = new THREE.Vector2(); this.near = []; }
  /** Kawalki wybuchu leza juz gdzie indziej, niz mowi ich prostopadloscian. */
  flown(q) { return q.wreck > 0 && shared.uWreck.value[q.wreck - 1] >= 0; }
  /** Czy plaszczyzna ciecia zabrala caly kawalek. `bez` to nazwa bryl wydzielonych przez `Solid.osobno`, ktorych teraz nie rysowac. */
  gone(q) { return !this.flown(q) && (q.hidden || q.zwiniety || q.osobno && q.osobno === this.bez || q.group !== GROUP.none && q.lo[2] > shared.uCut.value[q.group]); }
  /** Zakresy dla kamery `camera`; w goglach raz na klatke dla obu oczu naraz. */
  pick(mesh, renderer, camera, limit) {
    const { list, f, m, eye, near } = this, k = mesh.matrixWorld;
    m.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse).multiply(k); f.setFromProjectionMatrix(m); eye.setFromMatrixPosition(camera.matrixWorld).applyMatrix4(shared.uInv.value);
    const h = camera.isArrayCamera ? camera.cameras[0]?.viewport?.w ?? 1000 : renderer.getDrawingBufferSize(this.size).y, one = (camera.cameras?.[0] ?? camera).projectionMatrix.elements[5] * h / 2;
    let sum = 0; near.length = 0;
    for (const q of list) {
      if (this.gone(q) || (!this.flown(q) && (!f.intersectsBox(q.box) || this.sito && !this.sito.widzi(q)))) continue;
      q.d = q.box.distanceToPoint(eye); q.px = one / Math.max(q.d, 1);
      q.fine = q.px > (q.fine ? FAR : NEAR); q.thin = q.px > THIN; near.push(q);
      sum += q.n[1] + (q.fine ? q.n[0] : q.n[2]) + (q.thin ? q.n[3] : 0);
    }
    near.sort((a, b) => a.d - b.d);
    // Ponad budzet najpierw upraszcza sie to, co najdalej, a potem znikaja najdalsze drobiazgi.
    for (let i = near.length; sum > limit && i-- > 0;) { const q = near[i]; if (q.fine) { q.fine = false; sum += q.n[2] - q.n[0]; } }
    for (let i = near.length; sum > limit && i-- > 0;) { const q = near[i]; if (q.thin) { q.thin = false; sum -= q.n[3]; } }
    mesh._multiDrawCount = 0;
    for (const q of near) { const [a, b, c, d] = q.n; if (q.fine) put(mesh, q.at, a + b); else put(mesh, q.at + a, b + c); if (q.thin) put(mesh, q.at + a + b + c, d); }
    this.count = sum;
  }
  /** Cala makieta z daleka i bez drobiazgow: do cieni, wypieku i obrysu przekroju. */
  whole(mesh, skip) { mesh._multiDrawCount = 0; for (const q of this.list) if (!skip || !this.gone(q)) { const [a, b, c, d] = q.n; if (this.pelne) { put(mesh, q.at, a + b); put(mesh, q.at + a + b + c, d); } else put(mesh, q.at + a, b + c); } }
}
