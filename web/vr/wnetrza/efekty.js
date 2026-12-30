// Dym, para, pyl, plomienie, iskry i deszcz we wnetrzach. Kazdy strumien to jedno wywolanie rysowania, a tor kazdej czastki liczy karta.
// Obustronne, bo w sali odbitej (lewo za prawo) karta widzi kazda plaszczyzne od drugiej strony.
// Nic tu nie blyska: plomienie faluja lagodnie, a jasnosc zmienia sie najwyzej o kilka procent na sekunde.
import * as THREE from 'three';
import { Shader, tier } from '../tier.js';
import { FINISH } from '../look.js';
import { K } from '../styl.js';
import { stan } from './wyglad.js';

const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z);
const SZUM = `float h2(vec2 p) { return fract(sin(dot(p, vec2(12.99, 78.23))) * 43758.5); } float sz(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f); return mix(mix(h2(i), h2(i + vec2(1., 0.)), f.x), mix(h2(i + vec2(0., 1.)), h2(i + 1.), f.x), f.y); }`;
const kwadraty = (n, atr = {}) => { const g = new THREE.InstancedBufferGeometry(), q = new THREE.PlaneGeometry(2, 2), l = new Float32Array(4 * n); g.index = q.index; g.setAttribute('position', q.attributes.position); for (let i = 0; i < l.length; i++) l[i] = Math.random(); g.setAttribute('aLos', new THREE.InstancedBufferAttribute(l, 4)); for (const [k, [a, s]] of Object.entries(atr)) g.setAttribute(k, new THREE.InstancedBufferAttribute(a, s)); g.instanceCount = n; return g; };
/** Styl low-poly przerabia opis shadera `o` po swojemu, a zwykly wyglad bierze go bez zmian. */
const wStylu = (co, o, x) => K ? K.efekty[co](o, FINISH, x) : o;
const siatka = (g, m, kolej) => { K?.efekty.bryla(g, m); const o = new THREE.Mesh(g, m); o.frustumCulled = false; o.renderOrder = kolej; o.visible = false; return o; };
/** Ile czastek zostaje na slabszej karcie. */
export const ile = n => Math.max(4, Math.round(n * (tier.light ? 0.45 : 1)));
/** Jak jasno jest teraz w sali `p`: tym swiatlem swieca dym i para. */
export const jasno = p => Math.min(1.1, (p.u?.uSred.value ?? 0.5) * 1.5) * (0.06 + 0.94 * stan.uLampy.value.g + 0.1 * stan.uAwaria.value.g);

/** Kleby: dym, para albo pyl. `w`: skad [x, y, z], szer, v [x, y, z], rozrzut, zyje, r [od, do], unosi, opor, sufit, barwa, zar, alfa; `raz` puszcza je jeden raz, a nie bez konca. */
export class Kleby {
  constructor(n, w) {
    this.n = n = ile(n); const u = this.u = { uCzas: stan.uCzas, uSkad: { value: new THREE.Vector4() }, uV: { value: new THREE.Vector4() }, uR: { value: new THREE.Vector4() }, uT: { value: new THREE.Vector4() }, uBarwa: { value: new THREE.Color(1, 1, 1) }, uZar: { value: new THREE.Color(0, 0, 0) }, uAlfa: { value: 0 }, uIle: { value: 1 }, uTar: { value: new THREE.Vector4() }, uTarS: { value: new THREE.Vector4() } };
    this.mesh = siatka(kwadraty(n), new Shader(wStylu('kleby', { uniforms: u, transparent: true, depthWrite: false, side: THREE.DoubleSide, vertexShader: /* glsl */`
attribute vec4 aLos; uniform vec4 uSkad, uV, uR, uT; uniform float uCzas, uAlfa, uIle; varying vec3 vL; varying vec2 vK; varying float vA, vC, vT, vG;
void main() { // uT: czas zycia, chwila startu (-1: bez konca), na jak dlugo rozklada sie start, sufit; uR: promien od, do, unoszenie, opor
  float T = uT.x * (.75 + .5 * aLos.w), s = uT.y < 0. ? fract(uCzas / T + aLos.x) * T : uCzas - uT.y - aLos.x * uT.z, t = s / T, a = aLos.y * 6.283, b = aLos.z * 6.283; vec3 kier = vec3(cos(a) * cos(b * .5), abs(sin(b)) * .7, sin(a) * cos(b * .5));
  vec3 v = uV.xyz + kier * uV.w * (.4 + .8 * aLos.w); float o = uR.w > 0. ? (1. - exp(-s * uR.w)) / uR.w : s; vec3 p = uSkad.xyz + vec3(cos(b), 0., sin(b)) * uSkad.w * sqrt(fract(aLos.x * 7.3 + aLos.y)) + v * o; p.y += uR.z * s * s * .5 / (1. + s * uR.w);
  if (p.y > uT.w) { float nad = p.y - uT.w; p.xz += vec2(cos(a), sin(a)) * nad * (.5 + aLos.w); p.y = uT.w - .35 * aLos.z; } // Pod dachem dym rozchodzi sie na boki.
  float r = mix(uR.x, uR.y, sqrt(clamp(t, 0., 1.))) * (.7 + .6 * aLos.y); vec4 e = modelViewMatrix * vec4(p, 1.); float q = b + s * (aLos.y - .5) * .7; vec2 k = position.xy; vK = k; vC = aLos.x * 20.; vT = clamp(t, 0., 1.); vG = k.x * sin(q) + k.y * cos(q); vec2 bok = mat2(cos(q), sin(q), -sin(q), cos(q)) * k * r; e.xy += bok; vL = p + vec3(bok, 0.) * mat3(modelViewMatrix);
  vA = uAlfa * smoothstep(.4, 2., -e.z) * smoothstep(0., .10, t) * (1. - smoothstep(.55, 1., t)) * step(0., s) * step(aLos.w, uIle * 1.001); gl_Position = vA < .003 ? vec4(2., 2., 2., 1.) : projectionMatrix * e;
}`, fragmentShader: /* glsl */`
uniform vec3 uBarwa, uZar; uniform vec4 uTar, uTarS; varying vec3 vL; varying vec2 vK; varying float vA, vC, vT, vG; ${SZUM}
float przy() { if (uTarS.w <= 0.) return 1.; vec3 d = vL - uTarS.xyz; float h = dot(d, uTar.xyz); return smoothstep(0., 1.8, length(max(vec2(abs(h) - uTar.w, length(d - h * uTar.xyz) - uTarS.w), 0.))); } // Przy tarczy (pokrywie reaktora) klab rozplywa sie, zamiast ucinac sie prosta kreska.
void main() { float r = dot(vK, vK); if (r > 1.) discard; float n = sz(vK * 2.1 + vC) * .6 + sz(vK * 4.7 - vC) * .28 + sz(vK * 10. + vC) * .12, a = vA * przy() * (1. - r) * smoothstep(.10, .62, n + .35 * (1. - r)); if (a < .004) discard; vec3 c = uBarwa * (.62 + .5 * n + .28 * vG) + uZar * exp(-vT * 9.) * n; gl_FragColor = vec4(c, min(a, 1.));
  ${FINISH}
}` })), 7); this.ustaw(w);
  }
  ustaw(w) { const u = this.u, o = this.w = { ...this.w, ...w }; u.uSkad.value.set(...o.skad, o.szer ?? 0.2); u.uV.value.set(...(o.v ?? [0, 1, 0]), o.rozrzut ?? 0.3); u.uR.value.set(...(o.r ?? [0.2, 1.5]), o.unosi ?? 0, o.opor ?? 0); u.uT.value.set(o.zyje ?? 4, o.raz ?? -1, o.start ?? 0.6, o.sufit ?? 1e6); if (o.barwa) u.uBarwa.value.setRGB(...o.barwa); if (o.zar) u.uZar.value.setRGB(...o.zar); }
  /** Okragla tarcza, przy ktorej kleby maja sie rozplywac: siatka z osia `y`, promien i pol grubosci. */
  tarcza(m, r, h) { const n = new THREE.Vector3(0, 1, 0).applyQuaternion(m.quaternion); this.u.uTar.value.set(n.x, n.y, n.z, h); this.u.uTarS.value.set(m.position.x, m.position.y, m.position.z, r); }
  /** `sila` 0..1 (gestosc), `swiatlo` mnozy barwe. */
  tick(sila, swiatlo = 1, czesc = 1) { const u = this.u; u.uAlfa.value = sila * (this.w.alfa ?? 0.5); u.uIle.value = czesc; if (this.w.barwa) u.uBarwa.value.setRGB(...this.w.barwa).multiplyScalar(swiatlo); this.mesh.visible = sila > 0.004; }
  dispose() { this.mesh.removeFromParent(); this.mesh.geometry.dispose(); this.mesh.material.dispose(); }
}

/** Plomienie: pionowe jezyki w punktach `l` = [[x, y, z, szerokosc, wysokosc], ...]. */
export class Plomienie {
  constructor(l, { barwa = [1, 0.42, 0.10] } = {}) {
    const n = l.length, a = new Float32Array(4 * n), b = new Float32Array(n); l.forEach((q, i) => { a.set([q[0], q[1], q[2], q[3]], 4 * i); b[i] = q[4]; }); this.u = { uCzas: stan.uCzas, uSila: { value: 0 }, uBarwa: { value: new THREE.Color(...barwa) } };
    this.mesh = siatka(kwadraty(n, { aGdzie: [a, 4], aWys: [b, 1] }), new Shader(wStylu('plomienie', { uniforms: this.u, transparent: true, depthWrite: false, side: THREE.DoubleSide, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, vertexShader: /* glsl */`
attribute vec4 aLos, aGdzie; attribute float aWys; uniform float uSila, uCzas; varying vec2 vQ; varying float vC, vA;
void main() { vec3 p = aGdzie.xyz; vec4 e = modelViewMatrix * vec4(p, 1.); vec3 up = normalize((modelViewMatrix * vec4(0., 1., 0., 0.)).xyz), bok = normalize(cross(up, normalize(-e.xyz))); float k = .55 + .45 * uSila, h = aWys * k * (.9 + .1 * sin(uCzas * 1.9 + aLos.x * 6.)); vQ = vec2(position.x, position.y * .5 + .5); vC = aLos.x * 30.; vA = smoothstep(.5, 2.2, -e.z) * smoothstep(0., .12, uSila); e.xyz += bok * position.x * aGdzie.w * k + up * (vQ.y - .06) * h; gl_Position = vA < .004 ? vec4(2., 2., 2., 1.) : projectionMatrix * e; }`, fragmentShader: /* glsl */`
uniform float uCzas; uniform vec3 uBarwa; varying vec2 vQ; varying float vC, vA; ${SZUM}
void main() {
  vec2 q = vQ; float t = uCzas * 1.15; q.x += (sz(vec2(q.y * 2.4 - t * 1.3, vC)) - .5) * .75 * q.y; float n = sz(vec2(q.x * 2.2 + vC, q.y * 2.6 - t * 1.7)) * .58 + sz(vec2(q.x * 4.8 - vC, q.y * 5.4 - t * 2.9)) * .28 + sz(vec2(q.x * 10., q.y * 11. - t * 4.6) + vC) * .14;
  float w = mix(.95, .14, pow(q.y, .75)), s = 1. - smoothstep(w * .25, w, abs(q.x)), f = s * smoothstep(-.02, .10, q.y) * (1. - q.y) * 2.1 * smoothstep(.22, .74, n + .26 * s - .24 * q.y); if (f < .02) discard;
  vec3 c = uBarwa * (.22 * f + .55 * f * f) * mix(vec3(1., .62, .45), vec3(1.), smoothstep(.2, 1., f)) + vec3(.55, .42, .16) * smoothstep(.9, 1.9, f); gl_FragColor = vec4(c * vA, min(.7, f * .5) * vA);
  ${FINISH}
}` })), 6);
  }
  tick(sila) { this.u.uSila.value = sila; this.mesh.visible = sila > 0.01; }
  dispose() { this.mesh.removeFromParent(); this.mesh.geometry.dispose(); this.mesh.material.dispose(); }
}

/** Iskry: lecace kreski z miejsca `skad`; `raz` to chwila jednego snopu, a bez niej sypia sie caly czas. */
export class Iskry {
  constructor(n, w) {
    this.u = { uCzas: stan.uCzas, uSkad: { value: V() }, uV: { value: new THREE.Vector4() }, uT: { value: new THREE.Vector4(1.6, -1, 0.4, 0) }, uSila: { value: 0 } };
    this.mesh = siatka(kwadraty(ile(n)), new Shader(wStylu('iskry', { uniforms: this.u, transparent: true, depthWrite: false, side: THREE.DoubleSide, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor, vertexShader: /* glsl */`
attribute vec4 aLos; uniform vec3 uSkad; uniform vec4 uV, uT; uniform float uCzas, uSila; varying float vA, vT; varying vec2 vK;
void main() { float T = uT.x * (.5 + aLos.w), s = uT.y < 0. ? fract(uCzas / T + aLos.x) * T : uCzas - uT.y - aLos.x * uT.z, a = aLos.y * 6.283, b = acos(1. - 2. * aLos.z); vec3 v = uV.xyz + vec3(sin(b) * cos(a), cos(b), sin(b) * sin(a)) * uV.w * (.4 + .6 * aLos.w); float o = (1. - exp(-s * .9)) / .9; vec3 p = uSkad + v * o - vec3(0., 4.4 * s * s, 0.), w = v * exp(-s * .9) - vec3(0., 8.8 * s, 0.);
  if (p.y < uT.w) { p.y = uT.w + .01; w = vec3(w.x, 0., w.z) * .1; } vec4 e = modelViewMatrix * vec4(p, 1.); vec3 d = (modelViewMatrix * vec4(w, 0.)).xyz; vec2 k = normalize(d.xy + 1e-4); float l = .012 + .018 * length(d.xy); vK = position.xy; vT = s / T; vA = uSila * step(0., s) * (1. - smoothstep(.5, 1., vT)) * smoothstep(.4, 1.2, -e.z); e.xy += k * position.x * l + vec2(-k.y, k.x) * position.y * max(.007, -e.z * .0009); gl_Position = vA < .01 || vT > 1. ? vec4(2., 2., 2., 1.) : projectionMatrix * e; }`, fragmentShader: `varying float vA, vT; varying vec2 vK; void main() { float f = (1. - vK.x * vK.x) * (1. - vK.y * vK.y) * vA; gl_FragColor = vec4(mix(vec3(2.6, 1.7, .7), vec3(1.5, .35, .05), vT) * f, 0.); ${FINISH} }` })), 8); this.ustaw(w);
  }
  ustaw(w) { const o = this.w = { ...this.w, ...w }, u = this.u; u.uSkad.value.set(...o.skad); u.uV.value.set(...(o.v ?? [0, 4, 0]), o.rozrzut ?? 4); u.uT.value.set(o.zyje ?? 1.6, o.raz ?? -1, o.start ?? 0.4, o.dno ?? 0); }
  tick(sila) { this.u.uSila.value = sila; this.mesh.visible = sila > 0.01; }
  dispose() { this.mesh.removeFromParent(); this.mesh.geometry.dispose(); this.mesh.material.dispose(); }
}

/** Deszcz z kregow dysz: `kregi` = [[x, y, z, promien, ile], ...]; pada do `dno(r)`. Krople blisko oka sa kreskami, a dalej robi sie z nich szara zaslona. */
export class Deszcz {
  constructor(kregi, { n = 1400, dno = 0, wiatr = 0.35, stozek = 2.6 } = {}) {
    n = ile(n); const suma = kregi.reduce((a, k) => a + k[4], 0), a = new Float32Array(4 * n); for (let i = 0; i < n; i++) { let q = Math.random() * suma, k = kregi[0]; for (const e of kregi) { if (q < e[4]) { k = e; break; } q -= e[4]; } const m = Math.max(1, Math.round(k[4])), t = Math.floor(Math.random() * m) / m * 2 * Math.PI; a.set([k[0] + Math.cos(t) * k[3], k[1], k[2] + Math.sin(t) * k[3], t], 4 * i); }
    this.u = { uCzas: stan.uCzas, uSila: { value: 0 }, uBarwa: { value: new THREE.Color(1, 1, 1) }, uDno: { value: new THREE.Vector2(dno, wiatr) }, uStoz: { value: stozek } };
    this.mesh = siatka(kwadraty(n, { aGdzie: [a, 4] }), new Shader(wStylu('deszcz', { uniforms: this.u, transparent: true, depthWrite: false, side: THREE.DoubleSide, vertexShader: /* glsl */`
attribute vec4 aLos, aGdzie; uniform float uCzas, uSila, uStoz; uniform vec2 uDno; varying vec2 vK; varying float vA, vJ;
void main() { // Z dyszy woda leci stozkiem na boki, a po dwoch metrach spada juz pionowo z predkoscia graniczna.
  float H = aGdzie.y - uDno.x, T = H / 7.5, s = fract(uCzas / T * (.92 + .16 * aLos.y) + aLos.x) * T, b = aLos.z * 6.283, w = (1. - exp(-s * 1.6)) * uStoz * sqrt(aLos.w), y = 7.5 * s - 1.4 * (1. - exp(-s * 3.)); vec3 p = vec3(aGdzie.x + cos(b) * w, aGdzie.y - y, aGdzie.z + sin(b) * w), v = vec3(cos(b) * 4.2 * sqrt(aLos.w) * exp(-s * 1.6), -7.5, sin(b) * 4.2 * sqrt(aLos.w) * exp(-s * 1.6));
  vec4 e = modelViewMatrix * vec4(p, 1.); vec3 d = (modelViewMatrix * vec4(v, 0.)).xyz; float z = -e.z, gruba = max(.0035, z * .0011), l = .11 + .05 * aLos.y; vec2 k = normalize(d.xy + 1e-4); vK = position.xy; vJ = aLos.y < .4 ? .38 : 1.15; vA = uSila * .55 * min(1., .0035 / gruba * 2.2) * smoothstep(.25, .8, z) * smoothstep(0., .04, s); e.xy += k * position.x * l * length(d.xy) / 7.5 + vec2(-k.y, k.x) * position.y * gruba; gl_Position = vA < .004 || p.y < uDno.x ? vec4(2., 2., 2., 1.) : projectionMatrix * e; }`, fragmentShader: `uniform vec3 uBarwa; varying vec2 vK; varying float vA, vJ; void main() { gl_FragColor = vec4(uBarwa * vJ, vA * (1. - vK.x * vK.x) * (1. - vK.y * vK.y)); ${FINISH} }` })), 5);
  }
  tick(sila, swiatlo = 1) { this.u.uSila.value = sila; this.u.uBarwa.value.setRGB(0.80, 0.90, 0.98).multiplyScalar(swiatlo); this.mesh.visible = sila > 0.01; }
  dispose() { this.mesh.removeFromParent(); this.mesh.geometry.dispose(); this.mesh.material.dispose(); }
}

/** Kurtyna wody pod pierscieniem dysz: walec ze smugami, ktore spadaja. Z daleka robi deszcz, z bliska zanika i zostaja krople. */
export class Kurtyna {
  constructor(r, gora, dno = 0) {
    const H = gora - dno; this.u = { uCzas: stan.uCzas, uSila: { value: 0 }, uBarwa: { value: new THREE.Color(1, 1, 1) } };
    this.mesh = siatka(new THREE.CylinderGeometry(r, r + 1.8, H, 72, 1, true).translate(0, dno + H / 2, 0), new Shader(wStylu('kurtyna', { uniforms: this.u, transparent: true, depthWrite: false, side: THREE.DoubleSide, vertexShader: 'varying vec2 vQ; varying float vZ, vH; void main() { vQ = vec2(uv.x, position.y); vH = uv.y; vec4 e = modelViewMatrix * vec4(position, 1.); vZ = -e.z; gl_Position = projectionMatrix * e; }', fragmentShader: `
uniform float uCzas, uSila; uniform vec3 uBarwa; varying vec2 vQ; varying float vZ, vH; float los(float n) { return fract(sin(n * 12.9898) * 43758.5453); } ${SZUM}
float smugi(float k, float v, float d) { float x = vQ.x * k, i = floor(x), a = los(i + k), y = vQ.y * d + uCzas * v * d * (.8 + .4 * a) + a * 40., j = floor(y), f = fract(y); float w = smoothstep(.5, .12, abs(fract(x) - .5)); return w * step(.45, los(i * 1.7 + j * 3.1)) * f * (1. - f) * 4.; }
void main() { float bl = smoothstep(.0025, .0008, fwidth(vQ.x)), s = mix(.35, smugi(760., 7.5, .9) * .7 + smugi(430., 8.6, .55) * .6, bl), pas = .55 + .75 * sz(vec2(vQ.x * 26., vQ.y * .10 + uCzas * .55)); gl_FragColor = vec4(uBarwa, uSila * s * pas * .34 * smoothstep(1.2, 6., vZ) * smoothstep(1., .94, vH)); ${FINISH} }` }, r)), 4);
  }
  tick(sila, swiatlo = 1) { this.u.uSila.value = sila; this.u.uBarwa.value.setRGB(0.86, 0.94, 1.0).multiplyScalar(swiatlo); this.mesh.visible = sila > 0.01; }
}

/** Osmalenie: ciemna plama o miekkim, poszarpanym brzegu w punkcie `p`, o normalnej `n` i polosiach `a`, `b`. */
export function sadza(p, n, a, b, moc = 0.85, up = [0, 0, 1]) {
  const m = siatka(new THREE.PlaneGeometry(2, 2), new Shader(wStylu('sadza', { transparent: true, depthWrite: false, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1, uniforms: { uMoc: { value: moc }, uK: { value: new THREE.Vector3(p[0] * 3.1, a, b) } }, vertexShader: 'varying vec2 vQ; void main() { vQ = position.xy; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }', fragmentShader: `uniform float uMoc; uniform vec3 uK; varying vec2 vQ; ${SZUM} mat2 ob(float a) { return mat2(cos(a), sin(a), -sin(a), cos(a)); } void main() { vec2 q = vQ * uK.yz; q += .35 * vec2(sz(ob(.9) * q * 1.1 + 3.), sz(ob(2.1) * q * 1.1 + 9.)); float n = sz(ob(.6) * q * .8 + uK.x) * .46 + sz(ob(1.9) * q * 1.7 - uK.x) * .28 + sz(ob(2.8) * q * 3.7) * .16 + sz(ob(4.) * q * 8.3) * .10, r = length(vQ), f = smoothstep(1.05, .2, r + (n - .5) * .85) * smoothstep(1., .7, r); /* Kazda skala szumu jest obrocona, zeby nie bylo widac jego kratki. */ gl_FragColor = vec4(vec3(.012, .010, .008), f * uMoc * (.75 + .25 * n)); }` })), 1);
  const N = V(...n), u = V(...up).cross(N).normalize(); m.matrixAutoUpdate = false; m.matrix.makeBasis(u.clone().multiplyScalar(a), N.clone().cross(u).multiplyScalar(b), N).setPosition(...p); m.visible = true; return m;
}

/** Stopiony rdzen: krag o promieniu do `R`, ktory rozlewa sie po dnie. Skorupa ciemnieje, a szczeliny w niej zarza sie. */
export class Stop {
  constructor(R) { this.R = R; this.u = { uCzas: stan.uCzas, uIle: { value: 0 }, uZar: { value: 1 } }; this.mesh = siatka(new THREE.CircleGeometry(R, 64).rotateX(-Math.PI / 2), new Shader(wStylu('stop', { uniforms: this.u, transparent: true, vertexShader: 'varying vec2 vP; void main() { vP = position.xz; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }', fragmentShader: /* glsl */`
uniform float uCzas, uIle, uZar; varying vec2 vP; ${SZUM}
void main() { float R = ${R.toFixed(2)} * sqrt(uIle), r = length(vP) + (sz(vP * 1.4) - .5) * .9; float brzeg = smoothstep(R, R - .12, r); if (brzeg < .02 || uIle < .005) discard; vec2 q = vP * 1.6 + vec2(sz(vP + uCzas * .02), sz(vP.yx - uCzas * .017)) * 1.2; float a = abs(sz(q) - .5) + abs(sz(q * 2.3 + 7.) - .5) * .5, sz1 = smoothstep(.22, .02, a), g = uZar * (.18 + 1.25 * sz1) * (.92 + .08 * sin(uCzas * .7 + q.x));
  vec3 c = vec3(.035, .028, .024) + vec3(2.2, .55, .08) * g * g + vec3(.9, .10, .01) * g * .5 + vec3(1., .8, .4) * smoothstep(.9, 1.4, g) * .6; gl_FragColor = vec4(c, brzeg); ${FINISH} }` }, R)), 1); }
  tick(ile, zar = 1) { this.u.uIle.value = ile; this.u.uZar.value = 0.25 + 0.75 * zar; this.mesh.visible = ile > 0.005; }
}
