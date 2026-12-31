// Wnetrze komina chlodni: plaszcz oswietlony z gory, woda w basenie, ulewa pod zraszaczem, snop swiatla z wylotu, para i ptaki. Wszystko ma wlasne, tanie shadery:
// plaszcz zaslania drozsza bryle z makiety, wiec klatka w chlodni kosztuje mniej wiecej tyle, ile przedtem. Uklad pomostow i zraszacza jest w `chlodnia.js`.
// Woda pada, dopoki plynie przez zraszacze, a pary jest tyle, ile ciepla oddaje chlodnia. Wysokosci i promienie sa w ukladzie rysunku; `uM.w` to jeden metr.
import * as THREE from 'three';
import { FINISH } from './look.js';
import { HEAD, own } from './fluid.js';
import { Shader, tier } from './tier.js';
import { random } from './site.js';
import { noise } from './soft.js';
import { K } from './styl.js';
import { TAU, paint } from './solid.js';

/** Ile scian ma plaszcz od srodka i ile rzedow. */
export const KOMIN = { n: K ? 24 : 48, rzedy: 13 };
/** Pochylenie wzroku przy wejsciu i kat widzenia: razem obejmuja basen i wylot 80 m wyzej. */
export const PATRZ = 0.61;
export const kat = f => { const a = f.w / f.h; return a < 1 ? 102 : Math.min(94, 2 * Math.atan(Math.tan(64.5 * Math.PI / 180) / a) * 180 / Math.PI); };
/** Promien plaszcza od srodka na wysokosci `v` od gory: odrobine mniejszy niz w makiecie, zeby jej nie przecinal. */
export const powloka = (R, v) => (R(v) - 6 - 5 * (Math.min(v, 0.84) / 0.84) ** 3) * 0.94;
const PLASZCZ = 30;

/** Plaszcz: plaskie sciany z betonu, kazda w troche innym odcieniu. Wolane w skali wnetrza. */
export function komin(s, m, X) {
  const { q, i, H } = m, { n, rzedy } = KOMIN, los = random(17), y0 = m.dol, y1 = i.y1 - 8, me = 20, farby = Array.from({ length: 5 }, (_, k) => paint([156 + 4 * k, 152 + 4 * k, 141 + 4 * k], { rough: 0.95, tex: PLASZCZ }));
  const pkt = (k, y) => { const a = TAU * k / n, r = m.powloka(y) * q; return [X + r * Math.cos(a), y * q, r * Math.sin(a)]; };
  s.one(() => {
    for (let j = 0; j < rzedy; j++) for (let k = 0; k < n; k++) {
      const [a, b] = [j, j + 1].map(t => y0 + (y1 - y0) * t / rzedy), P = [pkt(k, a), pkt(k + 1, a), pkt(k + 1, b), pkt(k, b)], c = TAU * (k + 0.5) / n, dr = (m.powloka(b) - m.powloka(a)) / (b - a), l = Math.hypot(1, dr), N = [-Math.cos(c) / l, dr / l, -Math.sin(c) / l], f = farby[K ? Math.floor(5 * los()) : 2], o = s.n;
      P.forEach((p, e) => s.vertex(p, N, (k + (e === 1 || e === 2 ? 1 : 0)) / n, (p[1] / q - i.y0) * q / me, f)); s.quad(o, o + 1, o + 2, o + 3);
    }
    // Dolny brzeg plaszcza, zeby nie byl cienki jak kartka.
    for (let k = 0; k < n; k++) { const P = [pkt(k, y0), pkt(k + 1, y0)], o = s.n; for (const e of [0, 1]) for (const g of [1, 1.09]) s.vertex([X + (P[e][0] - X) * g, P[e][1], P[e][2] * g], [0, -1, 0], 0, 0, farby[1]); s.quad(o, o + 1, o + 3, o + 2); }
  });
}

// ---- Wspolne swiatlo --------------------------------------------------------------------------------------------

const SWIATLO = /* glsl */`
uniform vec3 uAir, uSun, uSunC; uniform float uLamps; uniform vec4 uM, uW, uP, uD;
// Oko przywyka do polmroku komina: barwa swiatla z wylotu idzie za pora dnia, a jasnosc zmienia sie mniej niz na dworze.
vec3 wylot() { return uAir * (.90 / pow(max(dot(uAir, vec3(.3, .55, .15)), .02), .6)); }
float wys(float y) { return clamp((y - uM.y) / uM.z, 0., 1.); }
float promien(float y) { float z = (.68 - wys(y)) / .68; return uP.z * (.62 + .38 * z * z); }
float para() { return clamp(state(8).x, 0., 1.15); }
// Slonce albo ksiezyc wpada przez wylot ukosem: czy z punktu \`p\` widac je przez otwor.
float slonce(vec3 p) { vec2 q = p.xz + uSun.xz * ((uM.y + uM.z - p.y) / max(uSun.y, .1)); return smoothstep(1., .92, dot(q, q) / (uW.w * uW.w)); }
vec3 mgla(float h) { return wylot() * mix(vec3(.52, .56, .60), vec3(1.34, 1.32, 1.28), h * h); }
// Nad pomostem i nad droga do niego nie ma zraszaczy.
float pada(vec2 p) { return smoothstep(uP.y * .97, uP.y * 1.05, length(p)) * (p.y > 0. ? smoothstep(uP.x * .85, uP.x * 1.1, abs(p.x)) : 1.); }
`;

const wezly = m => {
  const V = (...v) => ({ value: new THREE.Vector4(...v) }), me = 20 / m.q;
  return { uM: V(m.x, m.i.y0, m.H, me), uW: V(m.woda, m.zraszacz, m.dol, m.powloka(m.i.y1)), uP: V(m.pas, m.kolo, (m.W - 8) * 0.9, m.brzeg + 10 / m.q), uD: V(...m.drabina), uG: { value: m.galeria } };
};

/** Bryly wnetrza: plaszcz, pomosty, zraszacz, drabina i lampy. */
function bryly(m, u) {
  const mat = new Shader({ side: THREE.DoubleSide, uniforms: own(u), vertexShader: /* glsl */`
attribute vec2 aUv; attribute vec4 aTint, aSkin; ${HEAD}${SWIATLO}
varying vec3 vP, vN, vC, vL; varying vec4 vU; flat varying vec3 vEye; flat varying vec2 vS;
void main() {
  vec3 eye = (uInv * vec4(cameraPosition, 1.)).xyz; eye.x -= uM.x; vEye = eye; vP = position; vP.x -= uM.x; vN = normal; vC = pow(aTint.rgb, vec3(2.2)); vU = vec4(aUv, aSkin.z > ${PLASZCZ - 1}.5 ? 1. : 0., aTint.a); vS = vec2(para(), min(uLamps, 1.));
  float h = wys(position.y), dol = (position.y - uW.z) / uM.w; vec3 W = wylot(), N = normal;
  // Z gory swieci wylot, a od dolu to, co wpada miedzy slupami i odbija sie od wody.
  vL = W * (.42 + 2.3 * pow(h, 1.5)) * (1. + .42 * N.y) + W * vec3(1.15, 1., .88) * .55 * exp(-abs(dol + 1.) * .16) * (1. - .5 * abs(N.y)) + W * vec3(.35, .62, .95) * max(-N.y, 0.) * .5 * exp(-max(dol, 0.) * .2);
  vL *= 1. + .13 * sin(dot(N, vec3(9., 6., 11.)));
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.);
}`, fragmentShader: /* glsl */`
${HEAD}${SWIATLO} uniform float uG;
varying vec3 vP, vN, vC, vL; varying vec4 vU; flat varying vec3 vEye; flat varying vec2 vS;
void main() {
  float me = uM.w, h = wys(vP.y), n = .5, r2 = dot(vP.xz, vP.xz) / (me * me); vec3 N = normalize(vN), E = vP - vEye, col = vC, L = vL, W = wylot(), odb = vec3(0.); float mokro = 0.; if (dot(N, E) > 0.) N = -N; float dal = length(E) / me;
  // Lampy na spocznikach drabiny: plamy ciepla w rownych odstepach, coraz mniejsze ku gorze.
  vec2 d = vec2(vP.z * uD.x - vP.x * uD.y, vP.y - uD.z); d.y -= clamp(floor(d.y / uD.w + .5), 0., ${m.lampy}.) * uD.w + .7 * me; d /= me; float cieplo = vP.x * uD.x + vP.z * uD.y > 0. ? 1.5 / (1. + .7 * dot(d, d)) : 0.;
  if (vU.z > .5) {
    vec4 z = texture2D(uNoise, vec2(vU.y * .014, vU.x * 6.));${tier.light ? '' : ' n = texture2D(uNoise, vec2(vU.x * 4., vU.y * .011 - uTime * .016)).r;'}
    float w = fwidth(vU.y), f = min(fract(vU.y / 4.6), 1. - fract(vU.y / 4.6)) * 4.6; col *= (.78 + .44 * z.r) * (1. - .34 * smoothstep(.50, .74, z.g) * (1. - .6 * h)) * (1. - .26 * smoothstep(.06 + w, .03, f) * min(1., .10 / w));
    // Galeria: szesc lamp dookola. Na samym dole po betonie biega odblask wody.
    vec2 g = vec2((fract(vU.x * 6. + .125) - .5) * 1.047 * promien(vP.y) / me, (vP.y - uG) / me - 2.4); cieplo += 1.6 / (1. + .45 * dot(g, g));
    float b = exp(-max(vP.y - uW.z, 0.) / me * .22); if (b > .05) L += W * vec3(.6, .9, 1.) * b * smoothstep(.50, .66, textureLod(uNoise, vec2(vU.x * 9. + uTime * .013, vU.y * .09 - uTime * .021), 0.).r) * .55;
  }
  else if (abs(vP.y - uP.w) < .04 * me && N.y > .5) {
    // Pomost: krata z pasow, spoiny co 1,5 m i kaluze, w ktorych odbija sie wylot. Z daleka wzor sam sie rozplywa.
    vec2 p = vP.xz / me, w = fwidth(p) + 1e-4; float s = abs(fract(p.x / .06) - .5) * 2.; col *= mix(1., mix(.74, 1.14, smoothstep(.25, .45, s)), smoothstep(.030, .010, w.x)) * (1. - .45 * smoothstep(.02 + w.y, .012, abs(fract(p.y / 1.5 + .5) - .5) * 1.5) * min(1., .04 / w.y));
    float k = smoothstep(.52, .62, texture2D(uNoise, p * .11).r); vec3 R = reflect(E / (dal * me), vec3(0., 1., 0.)); mokro = k * (.10 + .80 * pow(1. - max(R.y, 0.), 4.)); col *= 1. - .35 * k; odb = W * mix(.55, 1.5, smoothstep(.3, .95, R.y));
  }
  L += vec3(1.25, .80, .42) * cieplo * vS.y; L += uSunC * .9 * slonce(vP) * max(dot(N, uSun), 0.);
  L += W * 1.5 * max(N.y, 0.) * exp(-r2 / 26.) * step(vP.y, uP.w + 2. * me);
  vec3 o = mix(col * L + vC * vU.w * 4.5 * vS.y, odb, mokro);
  // Para miedzy okiem a sciana: rzadka pod zraszaczem, gesta wyzej, wiec komin rozplywa sie w jasnosci.
  float wyzej = clamp((vP.y - uW.y) / max(vP.y - vEye.y, me), 0., 1.), g = 1. - exp(-dal * vS.x * mix(.0035, .019, wyzej) * (vU.z > .5 ? .35 + 1.3 * n : 1.)); o = mix(o, mgla(h) + uSunC * .10 * slonce(vP) * vS.x, g);
  gl_FragColor = vec4(o, 1.); ${FINISH}
}` });
  return new THREE.Mesh(m.bryly.geometry(), mat);
}

/** Lustro basenu: kregi od kropel, piana pod ulewa i odbicie komina. Zaslania wode z makiety, ktora tu bylaby gladka. */
function woda(c, m, u) {
  const g = new THREE.CircleGeometry(m.W - 9.2, 56).rotateX(-Math.PI / 2), mat = new Shader({ uniforms: own({ ...u, uAt: { value: m.i.at } }), vertexShader: /* glsl */`
${HEAD}${SWIATLO} uniform float uAt; varying vec3 vP; flat varying vec3 vEye, vB; flat varying vec2 vS;
void main() { vec4 s = state(int(uAt + .5)); vec3 P = vec3(position.x, min(uFloor - s.x, uW.x) + .2, position.z); vEye = (uInv * vec4(cameraPosition, 1.)).xyz - vec3(uM.x, 0., 0.); vP = P; vB = heat(s.y); vS = vec2(step(.01, state(12).w), para()); P.x += uM.x; gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.); }`, fragmentShader: /* glsl */`
${HEAD}${SWIATLO} varying vec3 vP; flat varying vec3 vEye, vB; flat varying vec2 vS;
vec3 los(vec2 p) { vec3 q = fract(vec3(p.xyx) * vec3(.1031, .1030, .0973)); q += dot(q, q.yxz + 33.33); return fract((q.xxy + q.yzz) * q.zyx); }
// Kregi w komorkach o boku \`b\` metrow: kazdy zaczyna sie w innym miejscu i chwili, rosnie i znika, zanim dojdzie do brzegu komorki.
vec3 kregi(vec2 p, float b, float k) {
  vec2 q = p / b + k * 7.31, i = floor(q); vec3 l = los(i + k * 19.); float t = uTime * (.75 + .5 * l.z) + 9. * l.x, n = floor(t); t -= n; vec2 s = .30 + .40 * los(i + n * 1.7 + k).xy, d = q - i - s; float r = length(d), w = r - .29 * t; float a = (1. - t) * (1. - t) * smoothstep(.05, .0, abs(w)); return vec3(d / max(r, .01) * a * sign(w + .012), a);
}
void main() {
  float me = uM.w; vec3 E = vEye - vP; float dal = length(E) / me; vec3 V = E / (dal * me); vec2 p = vP.xz / me; float leje = vS.x * mix(.22, 1., smoothstep(uP.y * .85, uP.y * 1.25, length(vP.xz)) * (vP.z > 0. ? smoothstep(uP.x * .4, uP.x * 2.2, abs(vP.x)) : 1.)), blisko = smoothstep(17., 6., dal);
  vec4 a = texture2D(uNoise, p * .043 + uTime * vec2(.011, .008)), b = texture2D(uNoise, p * .12 - uTime * vec2(.019, .013)); vec2 f = (vec2(a.r + a.a, b.r + b.a) - 1.) * (.05 + .16 * leje); vec3 k = vec3(0.);
  if (blisko > .0) k = (kregi(p, 1.25, 0.) + kregi(p, .80, 1.)${tier.light ? '' : ' + kregi(p, 1.9, 2.)'}) * blisko * leje;
  vec3 N = normalize(vec3(f.x + k.x * .30, 1., f.y + k.y * .30)), R = reflect(-V, N), W = wylot(); R.y = max(R.y, .012);
  // Co widac w odbiciu: miedzy slupami zorza, wyzej plaszcz, a prosto w gorze wylot.
  float rb = uP.z * 1.02, A = dot(R.xz, R.xz), B = dot(vP.xz, R.xz), C = min(dot(vP.xz, vP.xz) - rb * rb, 0.), s = (sqrt(max(B * B - A * C, 0.)) - B) / max(A, 1e-4), y = vP.y + R.y * s, h = wys(y); vec2 q = vP.xz + R.xz * s;
  float slup = smoothstep(.17, .24, abs(fract(atan(q.y, q.x) * 4.138) - .5)); vec3 odb = mix(W * vec3(1.05, .95, .85) * (.35 + .65 * slup), W * (.16 + .8 * h) * (1. + vS.y * h), smoothstep(-.06, .06, (y - uW.z) / uM.z)); odb = mix(odb, W * 1.8, smoothstep(.90, .99, (y - uM.y) / uM.z));
  float fr = .07 + .80 * pow(1. - max(dot(N, V), 0.), 4.), srod = exp(-dot(p, p) / 70.); vec3 o = vB * (.30 + .34 * a.r + .10 * srod) * (.45 + .75 * dot(W, vec3(.34))) + odb * fr;
  // Piana i bryzgi tam, gdzie leje najmocniej, a jasny grzbiet na kazdym kregu.
  o = mix(o, W * vec3(.80, .92, 1.), leje * (.10 + .42 * smoothstep(.50, .70, b.a * .6 + a.r * .4)) * smoothstep(2., 11., dal)); o += W * vec3(.55, .75, .9) * k.z * .55;
  o *= 1. - .35 * smoothstep(uP.y * .98, uP.y * .80, length(vP.xz)); o = mix(o, mgla(.12), (1. - exp(-dal * .010)) * leje);
  gl_FragColor = vec4(o, 1.); ${FINISH}
}` });
  mat.uniforms.uFloor.value = c.M.floor; return new THREE.Mesh(g, mat);
}

/** Krople: bliska ulewa dookola gracza i dalsze smugi w calym basenie. */
function deszcz(u) {
  const g = new THREE.InstancedBufferGeometry(), r = random(29), a = [], ile = tier.light ? [620, 760] : [1700, 2600]; g.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0]), 3)); g.setIndex([0, 1, 2, 0, 2, 3]);
  ile.forEach((n, k) => { for (let j = 0; j < n; j++) a.push(r(), r(), r(), k + 0.98 * r()); }); g.setAttribute('aA', new THREE.InstancedBufferAttribute(new Float32Array(a), 4)); g.instanceCount = a.length / 4;
  return new THREE.Mesh(g, new Shader({ transparent: true, depthWrite: false, side: THREE.DoubleSide, uniforms: own(u), vertexShader: /* glsl */`
attribute vec4 aA; ${HEAD}${SWIATLO} varying float vA; varying vec2 vQ; flat varying vec3 vK;
void main() {
  vec3 eye = (uInv * vec4(cameraPosition, 1.)).xyz, C, P; eye.x -= uM.x; float me = uM.w, e = fract(aA.w), a, g = uW.y - .5 * me; vQ = position.xy; vK = wylot() * vec3(.72, .94, 1.12);
  if (aA.w < 1.) {
    vec3 B = vec3(15., 11., 15.) * me; float v = (7.5 + 3. * e) * me; C = (fract(vec3(aA.x, aA.z, aA.y) - (eye + vec3(0., v * uTime, 0.)) / B) - .5) * B + eye;
    vec3 f = eye - C; float d = length(f.xz) / me; vec3 x = normalize(vec3(f.z, 0., -f.x)); a = .60 * smoothstep(.6, 2., d) * smoothstep(7.4, 5., d) * step(uW.x, C.y) * step(C.y, g);
    P = C + x * position.x * me * max(.007, d * .0015) + vec3(0., position.y * me * (.20 + .16 * e), 0.);
  } else {
    float t = fract(aA.z + uTime * (.50 + .16 * e)), y = mix(g, uW.x, t * (.45 + .55 * t)), q = 6.2832 * aA.x, R = uP.z * mix(.90, .96, t) * sqrt(mix(.12, 1., aA.y)); C = vec3(cos(q) * R, y, sin(q) * R);
    vec3 f = eye - C; float d = length(f.xz) / me; vec3 x = normalize(vec3(f.z, 0., -f.x)); a = .52 * smoothstep(0., .04, t) * smoothstep(3.5, 6., d);
    P = C + x * position.x * me * max(.016, d * .0019) + vec3(0., position.y * me * (.35 + 1.1 * t), 0.);
  }
  a *= step(.01, state(12).w) * step(.5, pada(C.xz)); vA = a; P.x += uM.x; gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.); if (a < .01) gl_Position = vec4(2., 2., 2., 1.);
}`, fragmentShader: /* glsl */`varying float vA; varying vec2 vQ; flat varying vec3 vK;
void main() { float a = step(abs(vQ.x), min((1. - vQ.y) * .62, (1. + vQ.y) * 2.6)) * vA; if (a < .01) discard; gl_FragColor = vec4(vK, a); ${FINISH} }` }));
}

/**
 * Trzy zaslony w jednej siatce: smugi ulewy na dwoch walcach, snop swiatla od wylotu do pomostu i jasnosc w samym wylocie. Mieszaja sie z gotowym mnoznikiem,
 * wiec snop moze tylko dodawac swiatla, a ulewa zaslaniac.
 */
function zaslony(m, u) {
  const P = [], A = [], I = [], me = 20 / m.q, walec = (r0, r1, y0, y1, k, n = 28) => { for (let j = 0; j <= n; j++) for (const e of [0, 1]) { const a = TAU * j / n, r = e ? r1 : r0; P.push(r * Math.cos(a), e ? y1 : y0, r * Math.sin(a)); A.push(j / n, e, k); } const o = P.length / 3 - 2 * n - 2; for (let j = 0; j < n; j++) { const [a, b, c, d] = k === 2 ? [2, 3, 1, 0] : [0, 1, 3, 2]; I.push(o + 2 * j + a, o + 2 * j + b, o + 2 * j + c, o + 2 * j + a, o + 2 * j + c, o + 2 * j + d); } };
  const Z = m.zraszacz, F = m.brzeg + 10 / m.q, top = m.i.y1; for (const r of tier.light ? [11] : [12.2, 7.2]) walec(r * me, r * me, m.woda, Z, 0); walec(4.1 * me, 9.5 * me, F, top - 2 * me, 1); walec(0.01, m.powloka(top) * 1.03, top - 1, top - 1, 2);
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('aA', new THREE.Float32BufferAttribute(A, 3)); g.setIndex(I);
  // Telefon rysuje tylko dalsza polowe kazdej zaslony: to polowa warstw, a blizsza i tak prawie ginie w kroplach.
  return new THREE.Mesh(g, new Shader({ transparent: true, depthWrite: false, side: tier.light ? THREE.BackSide : THREE.DoubleSide, premultipliedAlpha: true, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, uniforms: own(u), vertexShader: /* glsl */`
attribute vec3 aA; ${HEAD}${SWIATLO} varying vec3 vP, vA; flat varying vec3 vEye; flat varying vec2 vS;
void main() { vP = position; vA = aA; vEye = (uInv * vec4(cameraPosition, 1.)).xyz - vec3(uM.x, 0., 0.); vS = vec2(step(.01, state(12).w), para()); gl_Position = projectionMatrix * modelViewMatrix * vec4(position + vec3(uM.x, 0., 0.), 1.); }`, fragmentShader: /* glsl */`
${HEAD}${SWIATLO} varying vec3 vP, vA; flat varying vec3 vEye; flat varying vec2 vS;
void main() {
  vec3 V = normalize(vEye - vP), W = wylot(), c; float a, k = 1., g = clamp(vA.y, 0., 1.), me = uM.w, w = abs(dot(normalize(vec3(vP.x, 0., vP.z)), V)), dal = distance(vEye, vP) / me;
  if (vA.z < .5) {
    float y = (vP.y - uW.x) / me, n = texture2D(uNoise, vec2(y * .065 + uTime * .62, vA.x * floor(length(vP.xz) / me * 1.1 + .5))).g; a = vS.x * pada(vP.xz) * (.10 + .52 * smoothstep(.42, .74, n)) * ${tier.light ? '1.35' : '.62'} * smoothstep(.0, .5, w) * smoothstep(2., 6., dal) * smoothstep(0., .6, y + .3) * mix(1., .75, g); c = W * vec3(.64, .88, 1.06) * (.75 + .5 * exp(-y * .35));
  } else if (vA.z < 1.5) {
    // Snop widac tym lepiej, im wiecej w nim pary; brzegi ma miekkie, a w srodku plyna smugi.
    float n = texture2D(uNoise, vec2(vA.x * 2., vP.y / me * .006 - uTime * .012)).r; a = pow(min(w, 1.), 1.6) * mix(.28, .10, sqrt(g)) * mix(.35, 1., min(vS.y, 1.)) * (.55 + .9 * n) * smoothstep(0., .02, g) * smoothstep(1., .8, g); c = W * vec3(1.05, 1.04, 1.); k = 0.;
#ifdef TONE_MAPPING
    a *= mix(.45, .8, g); // Prosto na ekranie (telefon, gogle) to samo swiatlo dodaje sie mocniej niz w obrazie HDR.
#endif
  } else {
    float n = texture2D(uNoise, vP.xz / me * .035 + vec2(uTime * .012, -uTime * .017)).r; a = mix(.60, clamp(.55 + 1.1 * n, 0., 1.), min(vS.y * 1.4, 1.)); c = W * mix(1.25, 1.35 + .9 * n, min(vS.y, 1.));
  }
  if (a < .004) discard; gl_FragColor = vec4(c, 1.); ${FINISH}
  gl_FragColor = vec4(gl_FragColor.rgb * a, a * k);
}` }));
}

/** Para: duze, miekkie kleby bez zadnej krawedzi. Rusza nad zraszaczem, idzie w gore coraz szerzej i jasnieje, a druga, rzadka, snuje sie tuz nad woda. */
function para(u) {
  // Klab jest osmiokatem opisanym na kole, bo w rogach kwadratu karta liczylaby punkty, ktorych i tak nie widac.
  const g = new THREE.InstancedBufferGeometry(), r = random(5), a = [], [N, D] = tier.light ? [22, 5] : [64, 16], kat8 = Array.from({ length: 8 }, (_, k) => TAU * (k + 0.5) / 8), b8 = 1 / Math.cos(Math.PI / 8); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array(kat8.flatMap(q => [b8 * Math.cos(q), b8 * Math.sin(q), 0])), 3)); g.setIndex([0, 1, 2, 0, 2, 3, 0, 3, 7, 3, 4, 7, 4, 6, 7, 4, 5, 6]);
  // Zloty podzial rozklada kleby rowno dookola i rowno w czasie, wiec nigdzie nie robi sie dziura.
  for (let k = 0; k < N; k++) a.push(k / N, k * 0.618034 % 1, (k * 0.754878 + 0.2 * r()) % 1, 0.98 * r()); for (let k = 0; k < D; k++) a.push(k * 0.569840 % 1, k / D, r(), 1 + 0.98 * r()); g.setAttribute('aA', new THREE.InstancedBufferAttribute(new Float32Array(a), 4)); g.instanceCount = N + D;
  return new THREE.Mesh(g, new Shader({ transparent: true, depthWrite: false, uniforms: own(u), vertexShader: /* glsl */`
attribute vec4 aA; ${HEAD}${SWIATLO} varying vec2 vQ; varying vec3 vP; flat varying vec3 vR, vK; varying vec3 vL; flat varying float vA;
void main() {
  vec3 eye = (uInv * vec4(cameraPosition, 1.)).xyz, C; eye.x -= uM.x; float me = uM.w, S = para(), e = fract(aA.w), t, r, a; bool nisko = aA.w >= 1.;
  if (!nisko) { t = fract(aA.x + uTime * .036); float y = mix(uW.y - me, uM.y + uM.z + 5. * me, t), q = 6.2832 * aA.y + t * 1.4 + .25 * sin(uTime * .07 + 6. * e); r = me * (2.6 + 4.6 * sqrt(t)) * (.78 + .44 * e); float R = max(promien(y) * .98 - .55 * r, 0.) * sqrt(aA.z); C = vec3(cos(q) * R, y, sin(q) * R); a = S * mix(${tier.light ? '.74, .84' : '.62, .72'}, t) * smoothstep(0., .09, t) * smoothstep(1., .90, t); }
  else { t = fract(aA.x + uTime * (.035 + .02 * e)); float q = 6.2832 * aA.y + .2 * sin(uTime * .1 + 5. * e), R = mix(.95, .62, t) * uP.z; r = me * (1.7 + 2.2 * t); C = vec3(cos(q) * R, uW.x + me * (.5 + 7. * t), sin(q) * R); a = min(S * 1.4, 1.) * .22 * smoothstep(0., .25, t) * smoothstep(1., .55, t); if (C.z > 0.) a *= smoothstep(uP.x * .8, uP.x + r, abs(C.x)); }
  vec3 f = eye - C; float d = length(f); f /= d; a *= smoothstep(.9 * r, 2.2 * r, d); vec3 x = normalize(cross(abs(f.y) > .98 ? vec3(0., 0., 1.) : vec3(0., 1., 0.), f)), y_ = cross(f, x); float b = 6.283 * e + uTime * .03 * (aA.z - .5), co = cos(b), si = sin(b);
  vP = C + (x * (position.x * co - position.y * si) + y_ * (position.x * si + position.y * co)) * r; vQ = position.xy; vR = vec3(aA.yz * 5., e); vA = a; float h = wys(C.y), r2 = dot(C.xz, C.xz) / (me * me);
  // Jasnosc: ku gorze, w snopie na srodku i tam, dokad przez wylot dochodzi slonce.
  vK = mgla(h) * (.95 + .35 * exp(-r2 / 30.)); vL = uSunC * .16 * slonce(vP); gl_Position = projectionMatrix * modelViewMatrix * vec4(vP + vec3(uM.x, 0., 0.), 1.); if (a < .004) gl_Position = vec4(2., 2., 2., 1.);
}`, fragmentShader: /* glsl */`
${HEAD}${SWIATLO} varying vec2 vQ; varying vec3 vP, vL; flat varying vec3 vR, vK; flat varying float vA;
void main() {
  float d = dot(vQ, vQ); if (d > 1.) discard; float n = texture2D(uNoise, vQ * .22 + vR.xy + uTime * vec2(.002, -.006)).r, R = promien(vP.y);
  // Brzeg klebu i styk z plaszczem gasna same, wiec nie ma ani krawedzi, ani ciecia na scianie.
  float a = vA * (1. - d) * smoothstep(.36, .70, n + .26 * (1. - d)) * smoothstep(R * 1.04, R * .86, length(vP.xz)); if (a < .004) discard;
  gl_FragColor = vec4(vK * (.52 + .98 * n) + vL, a); ${FINISH}
}` }));
}

/** Kilka ptakow krazy w swietle pod wylotem: najmniejsza rzecz w kominie i jedyna, ktora sie w nim porusza sama. */
function ptaki(m, u) {
  const g = new THREE.InstancedBufferGeometry(), r = random(8), a = []; g.setAttribute('position', new THREE.BufferAttribute(new Float32Array([0, 0, -0.16, 0, 0, 0.20, 1, 0, -0.14, 0, 0, -0.16, 0, 0, 0.20, -1, 0, -0.14]), 3)); for (let k = 0; k < 5; k++) a.push(k / 5 + 0.1 * r(), 0.25 + 0.4 * r(), r(), r()); g.setAttribute('aA', new THREE.InstancedBufferAttribute(new Float32Array(a), 4)); g.instanceCount = 5;
  return new THREE.Mesh(g, new Shader({ side: THREE.DoubleSide, uniforms: own(u), vertexShader: /* glsl */`
attribute vec4 aA; ${HEAD}${SWIATLO} flat varying vec3 vK;
void main() {
  float me = uM.w, q = 6.2832 * aA.x + uTime * (.34 + .12 * aA.w), h = .52 + .14 * sin(uTime * .05 + 6.28 * aA.z) + .14 * aA.w, y = uM.y + uM.z * h, R = promien(y) * aA.y * (1. + .2 * sin(uTime * .21 + 9. * aA.w)); vec3 C = vec3(cos(q) * R, y, sin(q) * R), przod = vec3(-sin(q), 0., cos(q)), bok = vec3(cos(q), .25, sin(q));
  float m = max(0., sin(uTime * .5 + 6.28 * aA.w)), f = sin(uTime * 11. + 20. * aA.z) * .55 * m + .16; vec3 P = C + (bok * position.x * .62 + przod * position.z * -1. + vec3(0., abs(position.x) * f, 0.)) * me; vec3 E = (uInv * vec4(cameraPosition, 1.)).xyz; E.x -= uM.x;
  vK = mix(vec3(.03, .035, .04), mgla(h), 1. - exp(-distance(E, C) / me * .010 * para())); P.x += uM.x; gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.);
}`, fragmentShader: `flat varying vec3 vK; void main() { gl_FragColor = vec4(vK, 1.); ${FINISH} }` }));
}

/** Siatki wnetrza chlodni; `m` to miary i bryly z `chlodnia.js`. */
export function wnetrzeChlodni(c, m) {
  // Telefon dostaje szum dopiero ze stopniem `plyny`, a wejsc tu mozna wczesniej.
  const u = wezly(m), szum = own({}).uNoise; if (tier.phone) szum.value ??= noise(); const l = [bryly(m, u), woda(c, m, u), deszcz(u), zaslony(m, u), para(u), ptaki(m, u)]; m.bryly = null;
  // Plaszcz i woda najpierw: zaslonieta za nimi makieta odpada, zanim karta policzy jej barwe.
  [-2, -1, 3, 4, 5, 0].forEach((k, j) => { l[j].renderOrder = k; }); return l;
}
