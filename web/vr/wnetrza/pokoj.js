// Jedna sala: siatki z `Forma`, mapy swiatla, napisy, wskazowki i odbicia. Wspolrzedne sali w metrach, podloga glownego poziomu w y = 0.
import * as THREE from 'three';
import { Forma, G } from './forma.js';
import { B } from './czesci.js';
import { material, sala, stan, tekstura, zloz, woda, druga } from './wyglad.js';
import { arkusz } from './napisy.js';
import { liczba, zakres, granica } from './zywe.js';
import { many } from '../chunks.js';
import { offscreen } from '../look.js';
import { tier } from '../tier.js';
import { K } from '../styl.js';

const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), OBROT = new THREE.Matrix4(), LUSTRO = new THREE.Matrix4().makeScale(-1, 1, 1);
let puste = null; const biel = () => puste ??= (() => { const t = new THREE.DataTexture(new Uint8Array([128, 128, 128, 255]), 1, 1); t.needsUpdate = true; return t; })();
/** Mapy swiatla lezace obok kodu: nazwa -> {h, suma, zakres, sred}. Wczytuje je pierwsza sala. */
let spis = null; export const mapy = async () => spis ??= await fetch(new URL('./swiatlo/spis.json', import.meta.url)).then(r => r.ok ? r.json() : {}).catch(() => ({}));

/** Buduje bryle sali. To samo wywoluje skrypt, ktory wysyla ja do Blendera. */
if (K) K.sale.podsluchaj(Forma);
export function bryla(buduj, o, { gest = 9, bok = 2048, odbita = false, styl } = {}) { const f = new Forma({ gest, bok }); f.odbita = odbita; if (styl) K.sale.nastaw(f); const d = buduj(f, o); f.uloz(); return { f, d }; }

export class Pokoj {
  constructor(renderer, klucz, buduj, o, { mapa = klucz, dane, odbita = false }) { Object.assign(this, { renderer, klucz, buduj, o, mapa, dane, odbita, root: new THREE.Group(), ruchome: [], ready: false }); this.root.matrixAutoUpdate = false; this.f = new THREE.Frustum(); this.m = new THREE.Matrix4(); this.oko = V(); }
  async wczytaj() {
    this.styl = K?.sale.jego(this.mapa) ?? false; const { f, d } = bryla(this.buduj, this.o, { ...this.o.siatka, odbita: this.odbita, styl: this.styl }); this.d = d; this.mury = f.mury; this.podlogi = f.podlogi; this.koguty = f.koguty ?? []; const s = (await mapy())[this.mapa], dobra = s && s.suma === suma(f);
    if (s && !dobra) console.warn(`Mapa swiatla ${this.mapa} jest od innej bryly: ${s.suma} zamiast ${suma(f)}. Wypiecz ja od nowa (tools/blender/wnetrza).`);
    const adres = k => new URL(`./swiatlo/${this.mapa}-${k}.webp`, import.meta.url), [a, b] = dobra ? await Promise.all([tekstura(adres('a'), { max: tier.phone ? 1024 : undefined }), zloz(this.renderer, adres('b'), { max: tier.phone ? 512 : undefined })]) : [biel(), biel()];
    this.u = sala({ a, b, zakres: dobra ? s.zakres : [4, 0], pud: d.pud, srodek: d.srodek, sred: dobra ? s.sred : 0.5, basen: d.basen }); this.u.uOko = { value: new THREE.Matrix4() }; if (this.styl) this.u.uStyl = { value: K.sale.rodzaj(this.mapa) }; Object.assign(this.u, d.uniforms); this.wlasne = dobra ? [a, b] : [];
    const ark = arkusz(f.napisy, { max: (co, v) => v || zakres(co, this.dane), zone: (co, p, q) => granica(co, p, q), tablica: () => this.dane.tablica() }), N = f.kosze.napisy; f.napisy.forEach((q, i) => { let [u0, v0, u1, v1] = ark.miejsca[i]; if (this.odbita) [u0, u1] = [u1, u0]; N.U.set([u0, v0, u1, v0, u1, v1, u0, v1], 8 * i); }); this.ark = ark.t;
    this.swieci = new Set(f.lampy.map(l => G[l.zestaw])); for (const k of Object.values(f.kosze)) for (let i = 0; i < k.n; i++) this.swieci.add(k.S[4 * i] >> 4);
    if (this.styl) K.sale.uprosc(f, this); const g = f.gotowe(f.wys); this.siatki = []; for (const [k, q] of Object.entries(g)) {
      if (k === 'ruchome') { const m = new THREE.Mesh(q.g, material('ruchome', this.u)); m.frustumCulled = false; this.root.add(m); this.ruchome.push(m); continue; }
      const m = many(new THREE.Mesh(q.g, material(k, this.u, k === 'napisy' ? { uniforms: { uNapisy: { value: ark.t } } } : { defines: d.defines })), 2 * q.list.length); m.frustumCulled = false; m.renderOrder = { stale: 0, krata: 1, napisy: 2, szklo: 3 }[k] ?? 0; m.userData.list = q.list.map(c => ({ ...c, box: new THREE.Box3(V(...c.lo), V(...c.hi)) })); m.onBeforeRender = (r, s, c) => this._wybierz(m, c); this.root.add(m); this.siatki.push(m); this.trojkaty = (this.trojkaty ?? 0) + q.trojkaty;
    }
    if (d.basen) { const [x0, z0, x1, z1] = d.basen.brzegi, m = new THREE.Mesh(new THREE.PlaneGeometry(x1 - x0, z1 - z0).rotateX(-Math.PI / 2).translate((x0 + x1) / 2, d.basen.y, (z0 + z1) / 2), woda(this.u)); m.renderOrder = 2; this.tafla = m; this.root.add(m); }
    this._zegary(f.zywe); d.gotowe?.(this); if (this.odbita) this._odbij(d); this.ready = true; f.kosze = null; return this;
  }
  /** Odbita sala (lewo za prawo) rysuje sie z ta sama bryla i mapa swiatla, tylko z macierza odbicia, a napisy i tarcze wracaja na swoja strone. To, czego dotyka gracz, jest tu odbite naprawde. */
  _odbij(d) {
    const x = q => [-q[0], q[1], q[2]]; d.drzwi = Object.fromEntries(Object.entries(d.drzwi).map(([k, q]) => [k, { ...q, pos: x(q.pos), n: x(q.n) }])); d.miejsca = Object.fromEntries(Object.entries(d.miejsca).map(([k, q]) => [k, { ...q, pos: x(q.pos), yaw: -q.yaw, ...q.nad && { nad: x(q.nad) } }]));
    d.pud = [[-d.pud[1][0], d.pud[0][1], d.pud[0][2]], [-d.pud[0][0], d.pud[1][1], d.pud[1][2]]]; if (d.para) d.para = d.para.map(l => l.map(x)); for (const m of this.mury) { m.x = -m.x; if (!m.r) m.s = -m.s; }
    for (const q of this.podlogi) { q.x = -q.x; if (q.r) q.bez = q.bez?.map(b => [-b[2], b[1], -b[0], b[3]]); else if (q.os === 'z') q.s = -q.s; else q.c = -q.c; }
  }
  /** Punkt z ukladu gracza w ukladzie bryly: tak licza skutki awarii, ktore znaja polozenia maszyn. */
  tam(p) { return this.odbita ? V(-p.x, p.y, p.z) : p; }
  /** Zakresy trojkatow dla kamery: z bliska wszystkie, dalej bez drobiazgow, a daleko uproszczone. W goglach raz na klatke dla obu oczu. */
  _wybierz(mesh, camera) {
    const { f, m, oko } = this, xr = this.renderer.xr; if (xr.isPresenting && !this.zdjecie) { if (mesh.userData.klatka === this.klatka) return; mesh.userData.klatka = this.klatka; camera = xr.getCamera(); }
    f.setFromProjectionMatrix(m.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse).multiply(mesh.matrixWorld)); oko.setFromMatrixPosition(camera.matrixWorld).applyMatrix4(this.u.uOko.value); const [bl, dr] = this.zdjecie ? [0, 0] : this.zasieg ?? (tier.light ? [7, 9] : [13, 17]), l = [];
    for (const q of mesh.userData.list) { if (!f.intersectsBox(q.box)) continue; q.d = q.box.distanceToPoint(oko); l.push(q); } l.sort((a, b) => a.d - b.d); const S = mesh._multiDrawStarts, C = mesh._multiDrawCounts, w = mesh.geometry.index.array.BYTES_PER_ELEMENT * 3; let k = 0;
    const put = (at, n) => { if (!n) return; if (k && S[k - 1] + C[k - 1] / 3 * w === at * w) { C[k - 1] += 3 * n; return; } S[k] = at * w; C[k++] = 3 * n; }; for (const q of l) { const [a, b, c, e] = q.n; if (q.d < bl || !c) put(q.at, a + b); else put(q.at + a, b + c); if (q.d < dr) put(q.at + a + b + c, e); } mesh._multiDrawCount = k;
  }
  /** Wskazowki: jedna mala bryla powtorzona dla kazdego zegara. */
  _zegary(l) {
    this.zegary = l.filter(q => q.rodzaj === 'zegar'); if (!this.zegary.length) return; const f = new Forma(), n = { ...B.czarny, brud: 0 }; f.slup([[-0.18, -0.03], [0.05, -0.028], [0.86, -0.006], [0.86, 0.006], [0.05, 0.028], [-0.18, 0.03]], 0.05, 0.075, n); f.walec([0, 0, 0], [0, 0, 0.11], 0.075, n, { n: 12, kon: [1] }); const g = f.gotowe(f.uloz()).stale.g, m = this.wsk = new THREE.InstancedMesh(g, material('ruchome', this.u), this.zegary.length); m.frustumCulled = false; this.root.add(m);
    for (const z of this.zegary) { const n = V(...z.n), u = V(...z.up); z.max = z.max || zakres(z.co, this.dane); z.v = null; z.m = new THREE.Matrix4().makeBasis(u.clone().cross(n), u, n).scale(V(z.r * z.k, z.r * z.k, z.r * z.k)).setPosition(...z.p); }
  }
  /** Rzeczy zywe: `S` to stan z symulacji. Zegary maja bezwladnosc. */
  zyj(S, dt) {
    if (!this.ready) return; const drzy = Math.max(S[82], 3 * (this.drzy ?? 0)); if (this.wsk) { let rusza = false; this.zegary.forEach((z, i) => { const w = Math.min(1.06, Math.max(-0.02, (liczba(z.co, S, this.dane) - z.min) / (z.max - z.min))) + (drzy > 0.02 ? 0.035 * drzy * Math.sin(stan.uCzas.value * 29 + 1.7 * i) : 0); z.v = z.v === null ? w : z.v + (w - z.v) * (1 - Math.exp(-dt * 4)); if (Math.abs(z.v - (z.juz ?? 9)) < 4e-4) return; z.juz = z.v; rusza = true; this.wsk.setMatrixAt(i, this.m.multiplyMatrices(z.m, OBROT.makeRotationZ((this.odbita ? 1 : -1) * Math.PI * (0.75 + 1.5 * z.v)))); }); if (rusza) this.wsk.instanceMatrix.needsUpdate = true; }
    if (this.d.wal) for (const m of this.ruchome) { m.position.set(...this.d.wal); if (S[82] > 0.02) m.position.y += 0.02 * S[82] * Math.sin(S[6]); m.rotation.x = S[6] % (2 * Math.PI); } this.d.zyj?.(S, dt, this);
  }
  /** Wysokosc lustra wody w basenie. */
  lustro(y) { if (Math.abs(this.u.uLustro.value.x - y) < 0.002) return; this.u.uLustro.value.x = y; if (this.tafla) this.tafla.position.y = y - this.d.basen.y; }
  ustaw(macierz) { this.root.matrix.copy(macierz); if (this.odbita) this.root.matrix.multiply(LUSTRO); this.root.matrixWorldNeedsUpdate = true; }
  /** Raz na klatke, zanim cokolwiek sie narysuje. */
  licz(klatka) { this.klatka = klatka; this.u.uDruga.value = druga(this.swieci); this.root.updateWorldMatrix(true, false); this.u.uOko.value.copy(this.root.matrixWorld).invert(); }
  /** Zdjecie sali we wszystkie strony: to, co odbija sie w posadzce i blasze. Robi sie je na nowo, gdy zmieni sie swiatlo. */
  odbij() {
    const n = tier.light ? 128 : 256; if (!this.kostka) { this.kostka = new THREE.WebGLCubeRenderTarget(n, { type: THREE.HalfFloatType, generateMipmaps: true, minFilter: THREE.LinearMipmapLinearFilter }); this.aparat = new THREE.CubeCamera(0.2, 200, this.kostka); }
    const r = this.renderer, was = this.root.parent, w = this.root.matrix.clone(), s = new THREE.Scene(); s.matrixWorldAutoUpdate = true; s.add(this.root); const widac = this.root.visible; this.root.visible = true; this.root.matrix.identity(); this.root.matrixWorldNeedsUpdate = true; this.licz(-1); this.zdjecie = true; const odb = this.u.uOdb.value; this.u.uOdb.value = 0; this.u.uOdbicie.value = null; const pp = r.getPixelRatio?.();
    if (this.tafla) this.tafla.visible = false; this.aparat.position.set(...this.d.srodek); offscreen(r, null, () => { r.autoClear = true; r.setClearColor(0x050607, 1); this.aparat.update(r, s); }); this.u.uOdbicie.value = this.kostka.texture; this.u.uOdb.value = odb; this.zdjecie = false; if (this.tafla) this.tafla.visible = true; this.root.visible = widac; this.root.matrix.copy(w); this.root.matrixWorldNeedsUpdate = true; if (was) was.add(this.root); else s.remove(this.root);
  }
  dispose() { this.root.traverse(o => { o.geometry?.dispose(); o.material?.dispose?.(); }); this.wlasne?.forEach(t => t.dispose()); this.ark?.dispose(); this.kostka?.dispose(); }
}
/** Suma kontrolna ukladu platow: mapa swiatla pasuje tylko do tej bryly, dla ktorej powstala. */
export function suma(f) { let h = 2166136261; for (let i = 0; i < f.cw.length; i++) h = Math.imul(h ^ (f.cw[i] * 1024 + f.ch[i]), 16777619); return `${f.cw.length}-${f.wys}-${(h >>> 0).toString(16)}`; }
