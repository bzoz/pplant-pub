// To, co widac przez okna sal i przez drzwi na teren: prawdziwy swiat zza muru, sfotografowany we wszystkie strony. Zdjecie robi sie przy wejsciu, przy zmianie pory dnia
// przy burzy i gdy w miescie gasna albo zapalaja sie swiatla; miedzy tym okno kosztuje tyle co jedna tekstura.
import * as THREE from 'three';
import { offscreen } from '../look.js';
import { Shader, tier } from '../tier.js';
import { stan } from './wyglad.js';
import { G } from './forma.js';

// Kolejnosc scian szescianu: +x, -x, +y, -y, +z, -z. Miasto lezy na -z, a przed soba (+z) jest sama elektrownia, wiec tam chowa sie budynki.
const MIASTO = 5, PRZOD = 4;
export class Okno {
  constructor(spacer) { this.sp = spacer; this.kolej = []; this.czeka = 0; }
  /** Robi najwyzej jedna sciane zdjecia na klatke. `sale` to to, co teraz widac. */
  tick(dt, sale) {
    if (!sale.some(s => s.swieci?.has(G.dzien) || s.d?.drzwi?.teren)) return; const a = this.sp.app, w = a.world; if (w.kind !== 'land') return;
    const pora = `${w.key} ${Math.round(4 * (w.gale ?? 0))}`; if (this.pora !== pora || this.dla !== a.plant.c) { this.pora = pora; this.dla = a.plant.c; this.zmienia = 1.8; this.wszystko = true; } if (this.zmienia > 0) { this.zmienia -= dt; a.plant.tick(dt, 1); if (this.zmienia <= 0 || !this.gotowe) this.wszystko = true; }
    if (this.wszystko && !this.kolej.length) { this.wszystko = false; this.kolej = [MIASTO, 0, 1, 2, 3, PRZOD]; } this.czeka -= dt; if (w.stirred !== this.miasto && this.czeka <= 0 && !this.kolej.includes(MIASTO)) { this.kolej.unshift(MIASTO); this.czeka = 0.06; }
    if (!this.kolej.length && this.klisza && (this.lezy += dt) > 3) { this.klisza.dispose(); this.klisza = null; }
    if (this.kolej.length) { this.lezy = 0; const n = this.gotowe ? 1 : 6; for (let i = 0; i < n && this.kolej.length; i++) this._sciana(this.kolej.shift()); this.gotowe = true; stan.uWid.value = 1; }
  }
  _sciana(k) {
    const { app: a, renderer: r } = this.sp, { plant, world } = a, U = plant.layout.unit, root = plant.root, n = tier.phone ? 384 : tier.light ? 512 : 1024; if (k === MIASTO) this.miasto = world.stirred;
    if (!this.cel) { this.cel = new THREE.WebGLCubeRenderTarget(n, { type: THREE.HalfFloatType }); this.aparat = new THREE.CubeCamera(0.4, 14000, this.cel); this.aparat.coordinateSystem = r.coordinateSystem; this.aparat.updateCoordinateSystem(); stan.uWidok.value = this.cel.texture; this.odbitka = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), new Shader({ uniforms: { uA: { value: null } }, vertexShader: 'void main() { gl_Position = vec4(position.xy, 0., 1.); }', fragmentShader: 'uniform sampler2D uA; void main() { gl_FragColor = vec4(min(texelFetch(uA, ivec2(gl_FragCoord.xy), 0).rgb, vec3(30.)), 1.); }', depthTest: false, depthWrite: false })); this.odbitka.frustumCulled = false; }
    // Szescian nie ma wygladzania krawedzi, wiec zdjecie powstaje na osobnej kliszy i dopiero stamtad idzie na jego sciane.
    this.klisza ??= new THREE.WebGLRenderTarget(n, n, { type: THREE.HalfFloatType, samples: 4 });
    const h = plant.c.houses.find(q => q.kind === 'hall') ?? plant.c.houses[0], byl = [root.position.clone(), root.quaternion.clone(), root.scale.clone(), root.visible, plant.body.visible]; root.position.set(0, 0, 0); root.quaternion.identity(); root.scale.setScalar(1 / U); root.visible = true; plant.body.visible = k !== PRZOD; const deszcz = world.storm?.rain, pada = deszcz?.visible; if (pada) deszcz.visible = false; // Na zdjeciu krople by zastygly: splywaja po szybie.
    const x = h ? (h.x0 + h.x1) / 2 / U : 0, z = h ? -h.D / U - 2.5 : -30; this.aparat.position.set(x, Math.max(world.floor(x, z) + 6, 8.5), z); this.aparat.updateMatrixWorld(true); root.updateMatrixWorld(true); plant.aim();
    offscreen(r, null, () => { r.autoClear = true; r.setClearColor(0x000000, 1); r.setRenderTarget(this.klisza); r.render(a.scene, this.aparat.children[k]); this.odbitka.material.uniforms.uA.value = this.klisza.texture; r.setRenderTarget(this.cel, k); r.render(this.odbitka, this.aparat.children[k]); }); const [p, q, s, v, b] = byl; root.position.copy(p); root.quaternion.copy(q); root.scale.copy(s); root.visible = v; plant.body.visible = b; if (pada) deszcz.visible = true; root.updateMatrixWorld(true); plant.aim();
  }
  dispose() { this.cel?.dispose(); this.klisza?.dispose(); this.odbitka?.geometry.dispose(); this.odbitka?.material.dispose(); this.cel = this.aparat = this.klisza = this.odbitka = null; this.gotowe = false; this.pora = null; this.kolej = []; stan.uWid.value = 0; stan.uWidok.value = null; }
}
