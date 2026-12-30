// Skutki awarii widziane od srodka: para z peknietej rury, mgla, ktora gestnieje i opada, koguty i syrena, skaczace klocki plyty RBMK.
// Kamera nigdy nie drga, a swiatla migaja lagodnie i rzadziej niz raz na sekunde.
import * as THREE from 'three';
import { Shader, tier } from '../tier.js';
import { FINISH, shared } from '../look.js';
import { K } from '../styl.js';
import { stan } from './wyglad.js';
import { G } from './forma.js';
import { Zniszczenia } from './zniszczenia.js';
import './wybuch.js';

const jest = v => Math.max(0, Math.min(1, v)), N = tier.light ? 34 : 90;
/** Gdzie trzeba uciekac wzrokiem: co i jak mocno dzieje sie w sali `k`. Liczby sa z symulacji. */
function zdarzenia(S, kind, k, wHali) {
  const sila = S[37] > 0.5 || S[18] > 0.5 ? jest(S[52]) : 0, para = S[53] > 0, mokro = S[54] > 0, tu = k === 'maszynownia' ? wHali : (k === 'reaktor' || k === 'pompy') && !wHali, strach = kind === 'rbmk' && k === 'reaktor' ? jest((S[1] - 1.5) / 9) : 0, r = k === 'reaktor' || k === 'pompy';
  return { struga: tu && (para || mokro) ? Math.sqrt(sila) : 0, woda: tu && mokro && !para, strach, mgla: Math.max(tu && para ? 0.10 * Math.sqrt(sila) : 0, r && kind !== 'rbmk' && kind !== 'pool' ? 0.26 * S[60] : 0, 0.05 * strach, r && S[10] > 0.02 ? 0.05 : 0) };
}
export const alarm = S => S[16] > 0.5 || S[37] > 0.5 || S[18] > 0.5 || S[38] > 0.5 || S[1] > 1.3 || S[10] > 0.02;

export class Skutki {
  constructor(spacer) { this.sp = spacer; this.puls = 0; this.syrena = 0; this.kogut = null; this.zn = new Zniszczenia(spacer); }
  /** Klab pary: polozenie kazdego klebka liczy karta, wiec caly strumien to jedno wywolanie. */
  _para() {
    if (this.para) return this.para; const g = new THREE.InstancedBufferGeometry(), q = new THREE.PlaneGeometry(2, 2); g.index = q.index; g.setAttribute('position', q.attributes.position); const l = new Float32Array(4 * N); for (let i = 0; i < l.length; i++) l[i] = Math.random(); g.setAttribute('aLos', new THREE.InstancedBufferAttribute(l, 4)); g.instanceCount = N;
    const u = this.u = { uSkad: { value: new THREE.Vector3() }, uDokad: { value: new THREE.Vector3(1, 0, 0) }, uSila: { value: 0 }, uCzas: stan.uCzas, uPlyn: { value: 0 }, uKolor: { value: new THREE.Color() } };
    const m = this.para = new THREE.Mesh(g, new Shader((K ? o => K.efekty.strumien(o, FINISH) : o => o)({ uniforms: u, transparent: true, depthWrite: false, vertexShader: `attribute vec4 aLos; uniform vec3 uSkad, uDokad; uniform float uSila, uCzas, uPlyn; varying vec2 vK; varying float vA, vC;
void main() {
  float zyje = mix(1.7, 1., uPlyn), t = fract(uCzas / zyje * (.8 + .4 * aLos.w) + aLos.x), s = t * zyje, dal = mix(5.5, 7.5, uPlyn) * (1. - exp(-s * 1.9)) * (.35 + .65 * uSila), r = mix(.10 + 1.35 * t, .05 + .16 * t, uPlyn) * (.7 + .6 * aLos.y);
  vec3 bok = normalize(cross(uDokad, abs(uDokad.y) > .8 ? vec3(1., 0., 0.) : vec3(0., 1., 0.))), gora = cross(bok, uDokad); float a = aLos.z * 6.283, w = (.04 + .22 * dal * mix(.8, .35, uPlyn)) * sqrt(aLos.y);
  vec3 p = uSkad + uDokad * dal + (bok * cos(a) + gora * sin(a)) * w; p.y += mix(.55 * s * s * .4, -2.6 * s * s, uPlyn); vec4 e = modelViewMatrix * vec4(p, 1.); float blisko = smoothstep(.35, 1.6, -e.z);
  float o = aLos.w * 6.283 + s * (aLos.y - .5); vec2 k = position.xy; vK = k; vC = aLos.x * 20.; e.xy += mat2(cos(o), sin(o), -sin(o), cos(o)) * k * r; vA = uSila * blisko * smoothstep(0., .06, t) * (1. - smoothstep(.45, 1., t)) * mix(.34, .5, uPlyn); gl_Position = projectionMatrix * e;
}`, fragmentShader: `uniform vec3 uKolor; varying vec2 vK; varying float vA, vC; float h(vec2 p) { return fract(sin(dot(p, vec2(12.99, 78.23))) * 43758.5); } float sz(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f); return mix(mix(h(i), h(i + vec2(1., 0.)), f.x), mix(h(i + vec2(0., 1.)), h(i + 1.), f.x), f.y); }
void main() { float r = dot(vK, vK); if (r > 1. || vA < .004) discard; float n = sz(vK * 2.2 + vC) * .65 + sz(vK * 5. - vC) * .35, a = vA * (1. - r) * smoothstep(.12, .75, n + .35 * (1. - r)); gl_FragColor = vec4(uKolor * (.8 + .35 * n), a);
  ${FINISH}
}` }))); K?.efekty.bryla(g, m.material); m.frustumCulled = false; m.renderOrder = 6; m.visible = false; return m;
  }
  /** Koguty: najblizszy rozlewa bursztynowe swiatlo po scianach. Przelacza sie tylko wtedy, gdy wlasnie zgasl. */
  _koguty(p, dt, jest_) {
    this.jasno = (this.jasno ?? 0) + ((jest_ ? 1 : 0) - (this.jasno ?? 0)) * (1 - Math.exp(-dt * 3)); this.puls = (this.puls + dt / 1.4) % 1; const f = Math.max(0, Math.sin(this.puls * 2 * Math.PI)) ** 1.5 * this.jasno; stan.uMoc.value[G.alarm].setScalar(0.04 + 1.5 * f); if (f < 0.02 || this.sala !== p) { this.sala = p; let d = 1e9; this.kogut = null; const X = p.tam?.(this.sp.p).x ?? this.sp.p.x; for (const q of p.koguty ?? []) { const e = (q[0] - X) ** 2 + (q[1] - this.sp.p.y - 1.7) ** 2 + (q[2] - this.sp.p.z) ** 2; if (e < d) { d = e; this.kogut = q; } } }
    if (this.kogut) stan.uOgien.value.set(...this.kogut, f > 0.01 ? 13 : 0); stan.uOgienC.value.setRGB(1, 0.42, 0.06).multiplyScalar(0.55 * f);
  }
  tick(dt, p) {
    const S = this.sp.app.plant.S, { c, layout } = this.sp.app.plant, kind = layout.fuel, wHali = !!c.houses.length && S[37] > 0.5 && S[37] < 2.5, k = this.sp.tu, z = zdarzenia(S, kind, k, wHali);
    // Kazda sala ma swoja mgle: po awarii gestnieje w kilkanascie sekund, a potem opada przez minute.
    for (const s of this.sp.sale.values()) if (s.u) { const cel = s === p ? z.mgla : zdarzenia(S, kind, s.klucz, wHali).mgla, m = s.u.uMgla.value; m.w += (cel - m.w) * (1 - Math.exp(-dt / (cel > m.w ? 9 : 45))); if (m.w < 0.0008 && !cel) m.w = 0; }
    stan.uSkok.value = 0.34 * z.strach ** 0.7 * (k === 'reaktor' ? 1 : 0); this._koguty(p, dt, alarm(S)); const zr = p.d.para, oko = this.sp.p.y + 1.7; this.sila = (this.sila ?? 0) + ((zr?.length ? z.struga : 0) - (this.sila ?? 0)) * (1 - Math.exp(-dt * 3));
    if (this.sila > 0.01 && zr) { const m = this._para(); if (m.parent !== this.sp.swiat) this.sp.swiat.add(m); m.visible = true; const [a, b] = zr.reduce((q, r) => Math.abs(r[0][1] - oko) < Math.abs(q[0][1] - oko) ? r : q); this.u.uSkad.value.set(...a); this.u.uDokad.value.set(...b).normalize(); this.u.uSila.value = this.sila; this.u.uPlyn.value = z.woda ? 1 : 0; const l = stan.uLampy.value, e = stan.uAwaria.value, j = p.u?.uSred.value ?? 0.5; z.woda ? this.u.uKolor.value.setRGB(0.55, 0.68, 0.75) : this.u.uKolor.value.setRGB(0.9, 0.92, 0.94); this.u.uKolor.value.multiplyScalar(Math.min(1.1, j * 1.5) * (0.12 + 0.88 * l.g + 0.1 * e.g)); } else if (this.para) this.para.visible = false;
    // Basen reaktora szkolnego: gdy woda ucieka przez peknieta rure, lustro opada razem z nia.
    if (kind === 'pool' && p.d.basen?.dno !== undefined) { const m = c.M, i = m.find('pool') ?? m.find('vessel'), l = i ? m.floor - S[i.at] : 0; if (i && this.pelny?.c !== c) this.pelny = { c, l: Math.max(l, i.y0 + 1) }; if (i) p.lustro(p.d.basen.dno + (p.d.basen.y - p.d.basen.dno) * jest((l - i.y0) / (this.pelny.l - i.y0))); }
    // Od sprawdzania dzwieku jest `szum.js`: tu tylko mowi sie mu, co slychac.
    this.zn.tick(dt, S, p); const pali = this.zn.swieci; if (pali > 0.02) { const t = stan.uCzas.value, f = pali * (0.93 + 0.07 * Math.sin(t * 2.3) * Math.sin(t * 1.4 + 1)); stan.uOgien.value.set(...this.zn.gdzie, this.zn.zasieg ?? 26); stan.uOgienC.value.setRGB(...(this.zn.barwa ?? [1.25, 0.52, 0.16])).multiplyScalar(this.zn.barwa ? pali : f); }
    this.syczy = Math.max(z.struga, S[80] > 0 && k === 'maszynownia' ? Math.exp(-S[81] / 7) : 0); this.pozar = pali; this.deszczu = this.zn.deszczu; this.strach = Math.max(z.strach, 0.6 * this.zn.drzy); this.dzwoni = alarm(S);
  }
  poza() { if (this.para) this.para.visible = false; this.syczy = this.strach = this.pozar = this.deszczu = 0; this.dzwoni = alarm(this.sp.app.plant.S); }
  dispose() { this.para?.geometry.dispose(); this.para?.material.dispose(); this.para = null; this.sala = null; this.zn.dispose(); }
}
