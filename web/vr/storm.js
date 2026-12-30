// Burza nad elektrownia: ciezkie chmury, deszcz i piorun, ktory zrywa linie. Wczytuje sie dopiero przy pierwszej burzy. Miasto gasnie osobno (`town.js`).
// Blyski sa pojedyncze i lagodne; w goglach i przy wylaczonych animacjach zamiast blysku chmury powoli jasnieja i gasna.
import * as THREE from 'three';
import { Shader, tier } from './tier.js';
import { shared, FINISH } from './look.js';
import { own, EYE } from './world.js';

const V = (...a) => new THREE.Vector3(...a), smooth = (a, b, v) => { const t = Math.min(1, Math.max(0, (v - a) / (b - a))); return t * t * (3 - 2 * t); };
const quiet = matchMedia('(prefers-reduced-motion: reduce)');

/** Pora dnia pod chmurami: slonca prawie nie ma, niebo szarzeje, a latarnie juz swieca. */
export function dull(t, g) {
  const grey = (c, k) => { const m = (c[0] + c[1] + c[2]) / 3; return c.map((v, i) => (v + (m * [0.92, 1, 1.08][i] - v) * 0.7 * g) * (1 - k * g)); };
  return { ...t, light: grey(t.light, 0.90), fill: grey(t.fill, 0.36), amb: t.amb.map(v => v * (1 - 0.35 * g)), gain: t.gain * (1 - 0.62 * g), tint: grey(t.tint, 0), ground: t.ground.map(v => v * (1 - 0.45 * g)), haze: grey(t.haze, 0.62), lamps: Math.max(t.lamps, 0.5 + 0.45 * g), stars: t.stars * (1 - g), posts: Math.max(t.posts, 0.75 * g) };
}

export class Storm {
  constructor(world) {
    this.world = world; this.v = 0; this.flash = 0; this.root = new THREE.Group(); this.next = 5; this.told = -1; this.bolts = []; this.age = 0;
    const u = this.u = own({ uTime: shared.uTime, uV: { value: 0 }, uBolt: { value: new THREE.Vector4(0, 1, 0, 0) }, uHit: { value: 0 } }), add = (m, order) => { m.frustumCulled = false; m.renderOrder = order; m.visible = false; this.root.add(m); return m; };
    // Chmury: osobna kopula tuz za gorami, wiec niebo ze zdjecia i gwiazdy zostaja takie, jakie sa.
    this.dome = add(new THREE.Mesh(new THREE.IcosahedronGeometry(1, 2), new Shader({ side: THREE.DoubleSide, transparent: true, depthWrite: false, uniforms: u, vertexShader: 'varying vec3 vD; void main() { vD = position; vec4 p = projectionMatrix * vec4(mat3(viewMatrix) * position, 1.); gl_Position = p.xyww; }', fragmentShader: /* glsl */`
precision highp sampler2DArray; uniform sampler2DArray uDetail; uniform vec3 uFill, uHaze; uniform vec4 uBolt; uniform float uTime, uV; varying vec3 vD;
float s(vec2 p) { return texture(uDetail, vec3(p, 13.)).b; }
void main() {
  vec3 d = normalize(vD); if (d.y < -.03) discard; float h = max(d.y, 0.); vec2 p = d.xz / (h + .20), w = vec2(uTime * .0045, uTime * .0016);
  float a = s(p * .040 + w), b = s(p.yx * .095 - w * 1.4 + a * .10), c = s(p * .23 + w * 2.2 + b * .05), e = s(p.yx * .61 - w * 3.), n = a * .46 + b * .30 + c * .16 + e * .08, g = smoothstep(.34, .64, n);
  // Podstawa chmury jest ciemna, a miedzy klebami przeswituje jasniejsza szarosc; tuz nad ziemia wisi zaslona deszczu.
  vec3 o = uFill * mix(vec3(1.02, 1.04, 1.06), vec3(.20, .215, .245), g) * (.80 + .5 * c); o = mix(o, uHaze * .85 + uFill * .10, exp(-h * 8.) * .85);
  float t = uBolt.w * (1.7 * exp(-7. * (1. - dot(d, uBolt.xyz))) + .16) * (.25 + 1.5 * (1. - g) + .5 * c); o += vec3(.70, .78, 1.) * t;
  gl_FragColor = vec4(o, clamp(uV * 1.25 - .25 * (1. - n), 0., 1.)); ${FINISH}
}` })), 3.5);
    // Krople: kwadraciki w pudelku dookola oka. Im wyzej patrzy kamera, tym pudelko wieksze, wiec deszcz widac i z ziemi, i z lotu.
    const n = tier.phone ? 1100 : tier.light ? 1700 : 4200, g = new THREE.InstancedBufferGeometry(), q = new THREE.PlaneGeometry(2, 2), l = new Float32Array(4 * n).map(() => Math.random()); g.index = q.index; g.setAttribute('position', q.attributes.position); g.setAttribute('aSeed', new THREE.InstancedBufferAttribute(l, 4)); g.instanceCount = n;
    this.rain = add(new THREE.Mesh(g, new Shader({ transparent: true, depthWrite: false, uniforms: u, vertexShader: /* glsl */`
${EYE} attribute vec4 aSeed; uniform float uTime, uV; varying vec2 vK; varying float vA;
void main() {
  vEye = eye(); float uBig = clamp(vEye.y / 11., 1., 16.); vec3 B = vec3(26., 15., 26.) * uBig, v = vec3(1.7 + .5 * aSeed.w, -9., .8) * (uBig > 1. ? 1. + .25 * uBig : 1.); vP = (fract(aSeed.xyz + (v * mod(uTime, 600.) - vEye) / B) - .5) * B + vEye;
  vec4 e = modelViewMatrix * vec4(vP, 1.); vec3 f = (modelViewMatrix * vec4(normalize(v), 0.)).xyz; float m = length(f), z = -e.z / m, wide = max(.0055 * uBig, z * .0010), far = length((vP - vEye) / B * 2.); vec2 k = normalize(f.xy + 1e-5); vK = position.xy;
  vA = uV * min(1., .0055 * uBig / wide * 1.9) * smoothstep(.5 * uBig, 1.6 * uBig, z) * smoothstep(1., .62, far) * step(aSeed.w, uV * 1.05); e.xy += (k * position.x * length(f.xy) / m * (.19 + .14 * aSeed.w) * uBig + vec2(-k.y, k.x) * position.y * wide) * m; gl_Position = vA < .004 || vP.y < -8. ? vec4(2., 2., 2., 1.) : projectionMatrix * e;
}`, fragmentShader: /* glsl */`
uniform vec3 uFill, uHaze; uniform vec4 uBolt; varying vec2 vK; varying float vA; void main() { gl_FragColor = vec4(uHaze * 1.1 + uFill * 1.5 + vec3(.030, .034, .042) + vec3(.7, .78, 1.) * uBolt.w * .3, vA * .62 * (1. - vK.x * vK.x) * (1. - vK.y * vK.y)); ${FINISH} }` })), 9);
    // Piorun: lamana z odnogami, od chmur do slupa linii.
    this.bolt = add(new THREE.Mesh(new THREE.InstancedBufferGeometry(), new Shader({ transparent: true, depthWrite: false, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor, uniforms: u, vertexShader: /* glsl */`
attribute vec3 aA, aB; attribute float aWide; varying vec2 vK; varying float vW; void main() { vec4 a = projectionMatrix * modelViewMatrix * vec4(aA, 1.), b = projectionMatrix * modelViewMatrix * vec4(aB, 1.); if (a.w < .01 || b.w < .01) { gl_Position = vec4(2., 2., 2., 1.); return; } float s = projectionMatrix[1][1] / projectionMatrix[0][0]; vec2 d = (b.xy / b.w - a.xy / a.w) * vec2(s, 1.); d = normalize(d + 1e-6); vec4 p = position.x < 0. ? a : b; vK = vec2(position.x, position.y); vW = aWide; vec2 o = (vec2(-d.y, d.x) * position.y + d * position.x * .12) * .030 * (.35 + .65 * aWide); p.xy += o / vec2(s, 1.) * p.w; gl_Position = p; }`, fragmentShader: /* glsl */`
uniform float uHit; varying vec2 vK; varying float vW; void main() { float r = abs(vK.y); vec3 c = vec3(.80, .86, 1.) * smoothstep(.16, .05, r) * 3.2 * vW + vec3(.36, .46, 1.) * exp(-r * r * 9.) * smoothstep(1., .75, r) * .22 * vW; gl_FragColor = vec4(c * uHit, 0.); ${FINISH} }` })), 8);
  }
  get soft() { return this.world.renderer.xr.isPresenting || quiet.matches; }
  /** Rysuje nowy piorun, ktory konczy sie w `to` (metry). */
  _draw(to) {
    const A = [], B = [], W = [], line = (a, b, wide, deep) => { let l = [a, b]; for (let k = 0; k < 5; k++) { const o = []; for (let i = 0; i < l.length - 1; i++) { const p = l[i], q = l[i + 1], r = p.distanceTo(q) * 0.17; o.push(p, p.clone().add(q).multiplyScalar(0.5).add(V((Math.random() - 0.5) * r * 2, (Math.random() - 0.5) * r * 0.6, (Math.random() - 0.5) * r * 2))); } l = [...o, l.at(-1)]; } for (let i = 0; i < l.length - 1; i++) { A.push(...l[i].toArray()); B.push(...l[i + 1].toArray()); W.push(wide * (deep ? 1 - 0.8 * i / l.length : 1)); if (!deep && i > 3 && i < l.length - 6 && Math.random() < 0.18) { const d = l[i + 1].clone().sub(l[i]).normalize(), e = l[i].clone().addScaledVector(d, 60 + 90 * Math.random()).add(V((Math.random() - 0.5) * 150, 0, (Math.random() - 0.5) * 150)); line(l[i], e, 0.4, true); } } };
    line(V(to.x + (Math.random() - 0.5) * 180, to.y + 560, to.z - 60 + (Math.random() - 0.5) * 120), to, 1, false); const g = this.bolt.geometry = (this.bolt.geometry.dispose(), new THREE.InstancedBufferGeometry()), q = new THREE.PlaneGeometry(2, 2); g.index = q.index; g.setAttribute('position', q.attributes.position); for (const [k, a, s] of [['aA', A, 3], ['aB', B, 3], ['aWide', W, 1]]) g.setAttribute(k, new THREE.InstancedBufferAttribute(new Float32Array(a), s)); g.instanceCount = W.length;
  }
  /** Rozjasnienie: kierunek, sila i czy to piorun w linie. Nastepne czeka co najmniej kilka sekund. */
  _strike(dir, power, hit) { this.now = { t: 0, dir, power, hit, soft: this.soft }; this.u.uBolt.value.set(dir.x, dir.y, dir.z, 0); }
  /** Piorun w linie wysokiego napiecia: to on odcina elektrownie od miasta. */
  hit(say) { const m = this.world.mast; if (!m) return; const to = V(...m); this._draw(to); this._strike(to.clone().add(V(0, 260, 0)).normalize(), 1, true); this.next = 11 + 8 * Math.random(); say('rumble', 1.5, 210, 0.02, 1.4, 0.35); say('rumble', 1.3, 75, 0.25, 5.5, 0.5); }
  /** `v`: sila burzy 0..1, `grid`: czy siec stoi. Liczy sie takze wtedy, gdy gracz jest w srodku. */
  step(dt, v, grid, say) {
    const was = this.v; this.v += (v - this.v) * Math.min(1, dt * 1.3); if (Math.abs(v - this.v) < 0.004) this.v = v; const { u } = this, on = this.v > 0.01;
    if (this.grid && !grid && v > 0.5) this.late = was < 0.5 ? 1.1 : 0.12; this.grid = grid; if (this.late !== undefined && (this.late -= dt) <= 0) { this.late = undefined; this.hit(say); }
    if (this.v > 0.55 && !this.now && this.late === undefined && (this.next -= dt) <= 0) { this.next = 9 + 14 * Math.random(); const a = Math.random() * 2 * Math.PI, far = 1.5 + 4 * Math.random(); this._strike(V(Math.cos(a), 0.22, Math.sin(a)).normalize(), 0.34, false); say('rumble', 0.55 / far + 0.15, 95, 0.5, 3.5, far); }
    let f = 0, bolt = 0; const n = this.now; if (n) { n.t += dt; const t = n.t; if (n.soft) { f = n.power * 0.40 * smooth(0, 0.9, t) * (1 - smooth(1.0, 3.2, t)); bolt = 0.45 * smooth(0, 0.5, t) * (1 - smooth(0.7, 2.2, t)); } else { f = n.power * smooth(0, 0.05, t) * Math.exp(-Math.max(0, t - 0.05) * 3.6); bolt = smooth(0, 0.03, t) * Math.exp(-Math.max(0, t - 0.12) * 5.5); } if (t > (n.soft ? 3.2 : 1.6)) { this.now = null; f = bolt = 0; } }
    this.flash = f; u.uV.value = this.v; u.uBolt.value.w = f; u.uHit.value = n?.hit ? bolt : 0; this.bolt.visible = u.uHit.value > 0.004; this.dome.visible = on; this.rain.visible = on && this.v > 0.15 && !this.dry; if (!on && this.told <= 0) return;
    if ((this.age -= dt) < 0) { this.age = 2; const g = this.v > 0.15 ? 0.5 * this.v : 0; if (g > 0 || this.told > 0) say('deszcz', g); this.told = g; }
  }
  dispose() { for (const m of [this.dome, this.rain, this.bolt]) { m.geometry.dispose(); m.material.dispose(); } this.root.removeFromParent(); }
}
