// Para, dym, plomienie, iskry, deszcz i stopiony rdzen w stylu low-poly. Tor i gestosc sa te same co w `wnetrza/efekty.js`, ale dym i ogien to bryly o plaskich
// sciankach, tak jak para nad chlodnia. Klab nie rozplywa sie mgielka na brzegu: maleje i dopiero wtedy gasnie. Kazda funkcja dostaje opis zwyklego shadera i oddaje go po zmianach.
import * as THREE from 'three';
import { WSPOLNE_SALI, zmien } from './cienie.js';

const P = WSPOLNE_SALI, los = (x, y) => { const s = Math.sin(x * 127.1 + y * 311.7) * 43758.5453; return s - Math.floor(s); };
/** Bryla klebu: dwudziestoscian podzielony raz, lekko pogieciony. */
function klab(podzial) {
  const k = new THREE.IcosahedronGeometry(1, podzial).attributes.position, a = k.array; for (let i = 0; i < k.count; i++) { const f = 0.86 + 0.26 * los(Math.round(a[3 * i] * 50), Math.round(a[3 * i + 1] * 50) + 9 * Math.round(a[3 * i + 2] * 50)); a[3 * i] *= f; a[3 * i + 1] *= f * 0.92; a[3 * i + 2] *= f; } return { position: k };
}
/** Plomien: trzy jezyki, a kazdy z trzech warstw od czerwieni do zoltego srodka. `aJez`: przesuniecie w bok i w glab, wzrost, faza. `aWar`: warstwa i ton scianki. */
function plomien() {
  const p = [], j = [], w = []; for (let k = 0; k < 3; k++) for (const [dx, dz, h, f] of [[-0.44, -0.10, 0.62, 2.1], [0.42, 0.12, 0.72, 4.4], [0, 0, 1, 0]]) {
    const g = [1, 0.70, 0.42][k], H = [1, 0.74, 0.46][k], n = 6, krag = (r, y, o) => Array.from({ length: n }, (_, i) => { const a = 6.2832 * (i + o) / n; return [Math.cos(a) * r * g * (0.55 + 0.45 * h), y * h * H, Math.sin(a) * r * g * (0.55 + 0.45 * h)]; }), K = [krag(0.34, 0, 0), krag(0.50, 0.20, 0.5), krag(0.33, 0.55, 0), krag(0.001, 1, 0.5)];
    const tr = (a, b, c, t) => { p.push(...a, ...c, ...b); for (let q = 0; q < 3; q++) { j.push(dx, dz, h, f); w.push(k, t); } }; for (let s = 0; s < 3; s++) for (let i = 0; i < n; i++) { const m = (i + 1) % n, [A, B] = [K[s], K[s + 1]]; if (s % 2) { tr(A[i], A[m], B[m], los(i, s)); tr(A[i], B[m], B[i], los(i + 9, s)); } else { tr(A[i], A[m], B[i], los(i, s)); tr(A[m], B[m], B[i], los(i + 9, s)); } }
  } const at = (a, s) => new THREE.Float32BufferAttribute(a, s); return { position: at(p, 3), aJez: at(j, 4), aWar: at(w, 2) };
}
const BRYLY = { klab: () => klab(1), kropla: () => klab(0), plomien };
/** Zamienia kwadrat na bryle, o ktora prosi material. Atrybuty czastek zostaja. */
export function bryla(g, m) { const b = BRYLY[m.userData?.bryla]?.(); if (!b) return; g.setIndex(null); for (const [n, a] of Object.entries(b)) g.setAttribute(n, a);
  // Kleby wychodza rowno jeden za drugim: przy losowych przerwach z dymu robia sie osobne glazy.
  if (m.userData.bryla === 'klab') { const l = g.attributes.aLos; for (let i = 0; i < l.count; i++) l.setX(i, (i + 0.6 * l.getX(i)) / l.count); }
}

/** Obrot bryly klebu i swiatlo na jej sciankach. Dolne scianki sa chlodne, gorne cieple. */
const OBROT = 'vec3 obrot(vec3 v, float a, float b) { float c = cos(a), s = sin(a); v.xz = mat2(c, s, -s, c) * v.xz; c = cos(b); s = sin(b); v.xy = mat2(c, s, -s, c) * v.xy; return v; }';
const SCIANKA = /* glsl */`
vec3 bok(vec3 e) { vec3 n = normalize(cross(dFdx(e), dFdy(e))); return dot(n, e) > 0. ? -n : n; }
vec3 ton(vec3 n, float s) { return mix(vec3(.50, .59, .64), vec3(1.14, 1.10, 1.03), clamp(.48 + .40 * n.y - .15 * n.x + .10 * n.z + .10 * (s - .5), 0., 1.)); }`;
/** `FrontSide`, bo bryla idzie za macierza sali, a w odbitej sali three samo zamienia strony. Gesty dym kryje prawie calkiem. Mgielki, ktora na zwyklym rysunku ledwo widac, nie ma: z plaskich scianek robia sie z niej szklane kule. */
export const kleby = (o, FINISH) => ({ ...o, depthWrite: true, userData: { bryla: 'klab' }, side: THREE.FrontSide, vertexShader: zmien(o.vertexShader, [
  ['varying vec2 vK; varying float vA, vC, vT, vG;', `varying vec3 vE; varying float vA, vC, vT; ${OBROT}`],
  [/vec4 e = modelViewMatrix \* vec4\(p, 1\.\); float q[\s\S]*?mat3\(modelViewMatrix\);/, `vec4 e = modelViewMatrix * vec4(p, 1.); vC = aLos.x; vT = clamp(t, 0., 1.); float bl = smoothstep(.25, 2.2, -e.z - r * .6); r *= .74 * smoothstep(0., .14, t) * (1. - smoothstep(.50, 1., t)) * (.35 + .65 * bl);
  p += obrot(position, b + s * (aLos.y - .5) * .5, a) * r; vL = p; vE = (modelMatrix * vec4(p, 1.)).xyz - cameraPosition;`],
  [/vA = uAlfa \* smoothstep\(\.4, 2\., -e\.z\)[^;]*;/, 'vA = uAlfa * smoothstep(.16, .28, uAlfa) * bl * smoothstep(0., .08, t) * (1. - smoothstep(.72, 1., t)) * step(0., s) * step(aLos.w, uIle * 1.001);'],
  ['projectionMatrix * e;', 'projectionMatrix * modelViewMatrix * vec4(p, 1.);'],
]), fragmentShader: /* glsl */`
uniform vec3 uBarwa, uZar; uniform vec4 uTar, uTarS; uniform float uAlfa; varying vec3 vL, vE; varying float vA, vC, vT; ${SCIANKA}
float przy() { if (uTarS.w <= 0.) return 1.; vec3 d = vL - uTarS.xyz; float h = dot(d, uTar.xyz); return smoothstep(0., 1.8, length(max(vec2(abs(h) - uTar.w, length(d - h * uTar.xyz) - uTarS.w), 0.))); }
void main() { float a = min(vA * przy() * mix(.80, 1.75, smoothstep(.14, .32, uAlfa)), .97); if (a < .012) discard; vec3 n = bok(vE); gl_FragColor = vec4(uBarwa * mix(.55, 1., smoothstep(.10, .40, uBarwa.g)) * ton(n, vC) + uZar * exp(-vT * 8.) * (.30 - .42 * n.y) * step(n.y, .7), a); // Czarny dym nad ogniem swieci od spodu.
  ${FINISH}
}` });
/** Strumien pary albo wody z peknietej rury (`skutki.js`). */
export const strumien = (o, FINISH) => ({ ...o, depthWrite: true, userData: { bryla: 'klab' }, side: THREE.FrontSide, vertexShader: zmien(o.vertexShader, [
  ['varying vec2 vK; varying float vA, vC;', `varying vec3 vE; varying float vA, vC; ${OBROT}`],
  [/float o = aLos\.w \* 6\.283[\s\S]*?\* k \* r;/, `vC = aLos.x; r *= mix(.80, 1.05, uPlyn) * smoothstep(0., .05, t) * (1. - smoothstep(.45, 1., t)) * (.3 + .7 * blisko); p += obrot(position * vec3(1., mix(1., 1.7, uPlyn), 1.), aLos.w * 6.283 + s * (aLos.y - .5) * (1. - uPlyn), mix(aLos.z * 6.283, 0., uPlyn)) * r; e = modelViewMatrix * vec4(p, 1.); vE = (modelMatrix * vec4(p, 1.)).xyz - cameraPosition;`],
  ['smoothstep(0., .06, t) * (1. - smoothstep(.45, 1., t))', 'smoothstep(0., .04, t) * (1. - smoothstep(.75, 1., t))'],
]), fragmentShader: /* glsl */`
uniform vec3 uKolor; varying vec3 vE; varying float vA, vC; ${SCIANKA}
void main() { float a = min(vA * 2.3, .92); if (a < .012) discard; gl_FragColor = vec4(uKolor * ton(bok(vE), vC), a);
  ${FINISH}
}` });

/** Jezyki ognia. Bryla wolno sie kolysze i zmienia wysokosc, nic nie miga. */
export const plomienie = (o, FINISH) => ({ ...o, userData: { bryla: 'plomien' }, side: THREE.FrontSide, vertexShader: /* glsl */`
attribute vec4 aLos, aGdzie, aJez; attribute vec2 aWar; attribute float aWys; uniform float uSila, uCzas; varying vec2 vW; varying float vY, vA;
void main() {
  float k = .55 + .45 * uSila, f = aJez.w + aLos.x * 6.283, y = position.y, h = aWys * k * (.86 + .14 * sin(uCzas * 1.7 + f)), o = aLos.y * 6.283, c = cos(o), s = sin(o); vec3 q = vec3(position.x + aJez.x * (1. - .35 * y), 0., position.z + aJez.y * 2.) * aGdzie.w * k * (.94 + .06 * sin(uCzas * 2.3 + f * 1.7));
  q.x += (sin(uCzas * 1.5 - y * 3.2 + f) + .5 * sin(uCzas * 2.6 - y * 5. + f * 2.)) * .20 * y * y * aGdzie.w; q.z += cos(uCzas * 1.2 - y * 2.8 + f * 1.4) * .16 * y * y * aGdzie.w; q.xz = mat2(c, s, -s, c) * q.xz; q.y = (y - .05) * h;
  vec4 e = modelViewMatrix * vec4(aGdzie.xyz + q, 1.); vW = aWar; vY = y; vA = smoothstep(.5, 2.2, -(modelViewMatrix * vec4(aGdzie.xyz, 1.)).z) * smoothstep(0., .12, uSila); gl_Position = vA < .004 ? vec4(2., 2., 2., 1.) : projectionMatrix * e;
}`, fragmentShader: /* glsl */`
uniform vec3 uBarwa; varying vec2 vW; varying float vY, vA;
void main() { vec3 c = vW.x < .5 ? uBarwa * vec3(.72, .42, .28) : vW.x < 1.5 ? uBarwa * vec3(1.05, .95, .60) : uBarwa * vec3(1.25, 1.75, 1.9) + vec3(.1, .06, .02); float a = vA * (vW.x < .5 ? .62 : .88) * (1. - .35 * vY); gl_FragColor = vec4(c * (.84 + .32 * vW.y) * (1.08 - .28 * vY) * a, a);
  ${FINISH}
}` });
/** Iskry: pelne kreski w dwoch barwach. */
export const iskry = (o, FINISH) => ({ ...o, vertexShader: zmien(o.vertexShader, [['max(.007, -e.z * .0009)', 'max(.009, -e.z * .0012)']]), fragmentShader: `varying float vA, vT; varying vec2 vK; void main() { float a = smoothstep(.05, .2, vA) * step(abs(vK.y), .5 + .5 * vK.x); gl_FragColor = vec4(mix(vec3(1.9, 1.25, .5), vec3(1.0, .26, .04), smoothstep(.3, .6, vT)) * a * .9, 0.); ${FINISH} }` });

/** Krople: waskie, z obu stron ostre kreski, jasniejsze u dolu. */
export const deszcz = (o, FINISH) => ({ ...o, vertexShader: zmien(o.vertexShader, [['gruba = max(.0035, z * .0011)', 'gruba = max(.0050, z * .0013)'], ['.55 * min(1., .0035 / gruba * 2.2)', '.62 * min(1., .0050 / gruba * 1.9)']]), fragmentShader: `uniform vec3 uBarwa; varying vec2 vK; varying float vA, vJ; void main() { if (abs(vK.y) > min((1. + vK.x) * .62, (1. - vK.x) * 2.6)) discard; gl_FragColor = vec4(uBarwa * (vJ > .8 ? vec3(.92, 1.02, 1.06) : vec3(.40, .52, .60)), vA * mix(.5, 1., smoothstep(-.6, .7, vK.x))); ${FINISH} }` });
/** Sciana deszczu: dlugie waskie kliny spadaja w kolumnach, kazda kolumna ma wlasna predkosc. `r` to promien walca. */
export const kurtyna = (o, FINISH, r) => ({ ...o, fragmentShader: /* glsl */`
uniform float uCzas, uSila; uniform vec3 uBarwa; varying vec2 vQ; varying float vZ, vH; ${P}
float smugi(float x, float d, float v, float z) { float i = floor(x), a = khash(vec2(i, z)), y = vQ.y / d + uCzas * v / d * (.8 + .4 * a) + a * 40., j = floor(y), f = fract(y), w = abs(fract(x) - .5), b = max(fwidth(x), 1e-4); return step(khash(vec2(i, mod(j, 1024.) + z)), .34) * clamp((.17 * min(1. - f, f * 5.) - w) / b + .5, 0., 1.) * (1. - .55 * f); }
void main() {
  float x = vQ.x * ${(2 * Math.PI * r).toFixed(1)}, bl = smoothstep(.16, .05, fwidth(x)), pas = .55 + .75 * kstopnie(knoise(vec2(vQ.x * 26., vQ.y * .10 + uCzas * .55)), 4.), s = mix(.20, max(smugi(x * 13., .80, 7.5, 3.), .7 * smugi(x * 9. + .3, 1.2, 8.6, 9.)), bl);
  gl_FragColor = vec4(uBarwa * vec3(.84, .95, 1.), uSila * s * pas * .5 * smoothstep(1.2, 6., vZ) * step(vH, .975)); ${FINISH} }` });

/** Stopiony rdzen: kry skorupy o prostych bokach, a miedzy nimi szczeliny, z ktorych bije zar. */
export const stop = (o, FINISH, R) => ({ ...o, fragmentShader: /* glsl */`
uniform float uCzas, uIle, uZar; varying vec2 vP; ${P}
void main() {
  float R = ${R.toFixed(2)} * sqrt(uIle), r = length(vP) + (knoise(vP * 1.5) - .5) * 1.1, w = fwidth(vP.x) + fwidth(vP.y); if (r > R || uIle < .005) discard; vec2 q = vP * 1.35, i = floor(q), a = vec2(0.), n = a; float d = 9.;
  for (int y = -1; y < 2; y++) for (int x = -1; x < 2; x++) { vec2 g = i + vec2(x, y), k = g + .5 + .42 * sin(vec2(khash(g), khash(g + 57.)) * 6.283 + uCzas * .05) - q; float e = dot(k, k); if (e < d) { d = e; a = k; n = g; } }
  float s = 9.; for (int y = -2; y < 3; y++) for (int x = -2; x < 3; x++) { vec2 g = n + vec2(x, y); if (g == n) continue; vec2 k = g + .5 + .42 * sin(vec2(khash(g), khash(g + 57.)) * 6.283 + uCzas * .05) - q; s = min(s, dot(.5 * (a + k), normalize(k - a))); }
  float h = khash(n + 11.), z = uZar * (.94 + .06 * sin(uCzas * .7 + h * 6.)), szer = .025 + .055 * khash(n + 31.) + .08 * smoothstep(.9, 0., R - r), g = 1. - smoothstep(szer, szer + max(w * 1.4, .01), s), brzeg = smoothstep(szer + .12, szer, s);
  vec3 c = mix(vec3(.022, .018, .017), vec3(.055, .043, .038), h) * (.8 + .5 * smoothstep(0., .5, s)) + vec3(.55, .085, .012) * brzeg * z; c = mix(c, mix(vec3(1.05, .22, .02), vec3(1.9, .85, .20), smoothstep(szer, szer * .3, s)) * z, g); gl_FragColor = vec4(c, 1.); ${FINISH} }` });
/** Opar nad misa: mniejsze kleby, bo pelne bryly byloby widac przed murem i zaslonilyby zar. */
export const opar = { szer: 0.55, v: [0, 0.75, 0.05], rozrzut: 0.10, r: [0.25, 0.85], barwa: [0.46, 0.41, 0.38], alfa: 0.34 };
/** Osmalenie w trzech tonach o prostych, poszarpanych brzegach. */
export const sadza = o => ({ ...o, fragmentShader: `uniform float uMoc; uniform vec3 uK; varying vec2 vQ; ${P} void main() { vec2 q = vQ * uK.yz; float n = kfbm(q * .8 + uK.x), r = length(vQ), f = kprog(clamp(1.35 - r * 1.25 + (n - .5) * 1.1, 0., .999) * 3.) / 3. * smoothstep(1., .93, r); if (f < .02) discard; gl_FragColor = vec4(vec3(.014, .012, .010), f * uMoc); }` });
