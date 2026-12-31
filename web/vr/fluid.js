// To, co w elektrowni zyje: woda i para w rurach i zbiornikach, rdzen z pretami, para nad chlodnia, krople i lampki.
// Wszystko czyta stan modelu z jednej tekstury, wiec w kazdej klatce wysyla sie na karte tylko te jedna tablice.
import * as THREE from 'three';
import { Shader, tier } from './tier.js';
import { shared, LIGHT, STATE, FINISH, WYPALENIE, offscreen } from './look.js';
import { K } from './styl.js';
import { Solid, TAU, paint, GROUP as G } from './solid.js';
import { random } from './site.js';
import { columns, isBlock } from './rbmk.js';

export const HEAD = (K ? K.cienie.ciepla : f => f)(/* glsl */`
uniform float uCut[9]; uniform mat4 uInv; uniform float uTime, uFloor, uJasno; uniform sampler2D uNoise;
${STATE}
vec3 heat(float t) { float k = clamp(t, 0., 1.) * 2.; return pow(mix(mix(vec3(.118, .482, .878), vec3(.604, .357, .816), min(k, 1.)), vec3(1., .478, .235), max(k - 1., 0.)), vec3(2.2)); }`);
export const own = extra => ({ ...shared, uFloor: { value: 0 }, uNoise, ...extra });
const uNoise = { value: null };

/** Szum do wody i pary: R chmury, G smugi, B pecherze, A ziarno. */
export function makeNoise(renderer) {
  const t = new THREE.WebGLRenderTarget(256, 256, { wrapS: THREE.RepeatWrapping, wrapT: THREE.RepeatWrapping, minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: true, depthBuffer: false });
  const m = new Shader({ depthTest: false, depthWrite: false, vertexShader: 'varying vec2 vUv; void main() { vUv = uv; gl_Position = vec4(position.xy, 0., 1.); }', fragmentShader: /* glsl */`
varying vec2 vUv;
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 u, vec2 n) { vec2 p = u * n, i = floor(p), f = fract(p); f = f * f * (3. - 2. * f); vec2 a = mod(i, n), b = mod(i + 1., n); return mix(mix(hash(a), hash(vec2(b.x, a.y)), f.x), mix(hash(vec2(a.x, b.y)), hash(b), f.x), f.y); }
float fbm(vec2 u, vec2 n) { float s = 0., a = .5; for (int i = 0; i < 5; i++) { s += a * noise(u, n); n *= 2.; a *= .5; } return s / .97; }
void main() {
  vec2 p = vUv * 12., i = floor(p); float d = 0.;
  for (int y = -1; y < 2; y++) for (int x = -1; x < 2; x++) { vec2 g = i + vec2(x, y), c = mod(g, 12.); vec2 o = vec2(hash(c), hash(c + 5.)) * .8 + .1; float r = .12 + .32 * hash(c + 9.); d = max(d, smoothstep(r, r * .35, length(g + o - p)) * step(.35, hash(c + 21.))); }
  gl_FragColor = vec4(fbm(vUv, vec2(4.)), fbm(vUv, vec2(3., 18.)), d, fbm(vUv + .3, vec2(20.)));
}` });
  const quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), m); quad.frustumCulled = false;
  offscreen(renderer, t, () => renderer.render(quad, new THREE.Camera()));
  quad.geometry.dispose(); m.dispose(); uNoise.value = t.texture;
}

const buffer = (g, name, list, n) => g.setAttribute(name, new THREE.BufferAttribute(new Float32Array(list), n));
const instanced = (g, name, list, n) => g.setAttribute(name, new THREE.InstancedBufferAttribute(new Float32Array(list), n));
const still = m => { m.frustumCulled = false; m.matrixAutoUpdate = false; return m; };

// ---- Rury ------------------------------------------------------------------------------------------------------

/** Wsteg w plaszczyznie ciecia jest tyle, ile rur i kanalow; kazda pokazuje przekroj plynu i dno rury za nim. */
export function makeRibbons(c) {
  const place = [], side = [], flow = [], slot = [], idx = [];
  c.ribbons.sort((a, b) => a.order - b.order);
  c.ribbons.forEach((r, k) => {
    r.phase = c.phases + k;
    const { p, t, s } = r.way;
    p.forEach((q, j) => {
      const n = place.length / 3, T = t[j], l = Math.hypot(T[0], T[1]) || 1, N = [-T[1] / l, T[0] / l];
      for (const e of [-1, 1]) { place.push(...q); side.push(N[0], N[1], e, r.flat ? 1 : 0); flow.push(s[j], r.half, r.group, k * 0.012); slot.push(r.at, r.phase, r.len); }
      if (j) idx.push(n - 2, n - 1, n, n, n - 1, n + 1);
    });
  });
  const g = new THREE.BufferGeometry();
  buffer(g, 'position', place, 3); buffer(g, 'aSide', side, 4); buffer(g, 'aFlow', flow, 4); buffer(g, 'aSlot', slot, 3); g.setIndex(idx);
  const m = new Shader({ side: THREE.DoubleSide, uniforms: own(), vertexShader: /* glsl */`
attribute vec4 aSide; attribute vec4 aFlow; attribute vec3 aSlot; ${HEAD}
varying vec3 vP; varying vec4 vF; flat varying vec4 vT0; flat varying vec4 vT1; flat varying vec4 vT2; flat varying vec3 vK; flat varying vec3 vEye; flat varying vec2 vN;
void main() {
  float cut = uCut[int(aFlow.z + .5)], r = aFlow.y, d = cut - position.z, w = aSide.w > .5 ? (abs(d) < 50. ? r : 0.) : sqrt(max(r * r - d * d, 0.));
  vec3 P = position + vec3(aSide.xy * aSide.z * w, w > 0. ? d + .5 + aFlow.w : 0.);
  int a = int(aSlot.x + .5); vT0 = state(a); vT1 = state(a + 4); vT2 = state(a + 8);
  // Rury, ktora urwal wybuch, nie ma: dwojka zamiast jedynki przy peknieciu.
  if (vT2.w > 1.5) P = vec3(0., -1e5, 0.);
  int f = int(aSlot.y + .5); vK = vec3(state(f)[f & 3], aSlot.z, aSide.w);
  vP = P; vF = vec4(aFlow.x, aSide.z * w, r, d); vN = aSide.xy; vEye = (uInv * vec4(cameraPosition, 1.)).xyz;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.);
}`, fragmentShader: K ? K.cienie.rura(HEAD, LIGHT, FINISH) : /* glsl */`
${HEAD}${LIGHT}
varying vec3 vP; varying vec4 vF; flat varying vec4 vT0; flat varying vec4 vT1; flat varying vec4 vT2; flat varying vec3 vK; flat varying vec3 vEye; flat varying vec2 vN;
void main() {
  float s = vF.x, r = vF.z, len = vK.y, y = uFloor - vP.y;
  // Promien wchodzi w rure i trafia w jej dno: stad glebia i zakrzywienie.
  vec3 V = normalize(vP - vEye); vec2 T = vec2(vN.y, -vN.x);
  vec3 q = vec3(dot(V.xy, T), dot(V.xy, vN), V.z), o = vec3(0., vF.y, clamp(vF.w, -r, r));
  float a = max(q.y * q.y + q.z * q.z, 1e-4), b = o.y * q.y + o.z * q.z, c = o.y * o.y + o.z * o.z - r * r, h = (-b + sqrt(max(b * b - a * c, 0.))) / a;
  if (vK.z > .5) h = min(h, r * 1.2);
  vec3 hit = o + q * h, N = normalize(vec3(-(hit.y * vN), -hit.z)); if (vK.z > .5) N = vec3(0., 0., 1.);
  float open = smoothstep(-.4, 1., N.z) * .8 + .2, up = N.y * .5 + .5;
  vec3 wall = vec3(.27, .29, .31) * (uFill * 1.4 + uSunC * .10 * max(dot(N, uSun), 0.) + .05) * open * (.6 + .5 * up);
  float e_ = clamp(s, .01, len - .01); bool wet = (e_ < vT1.z && y > vT1.w) || (e_ > len - vT2.x && y > vT2.y);
  float warm = mix(vT0.y, vT0.z, clamp(s / len, 0., 1.)), ph = vK.x;
  vec3 col = wall;
  if (vT2.z > .5 && wet) {
    vec3 w = heat(warm) * (1. + .5 * uJasno);
    float d = 1. - exp(-h / r * 1.5);
    float n = texture2D(uNoise, vec2((s - ph) / 95., vF.y / 60. + s * .0007)).g, m = texture2D(uNoise, vec2((s + hit.x - ph * .8) / 60., hit.y / 48. + .37)).g;
    float k = .60 + 1.25 * (n - .32) + .55 * (m - .5);
    col = mix(wall * w * 2.6, w * (.50 + .30 * up) * k * 1.9, .35 + .65 * d);
    col += pow(max(n - .55, 0.) * 2.2, 2.) * mix(w, vec3(1.), .55) * .9;
    float f = vT1.y; if (f > .01) { float e = texture2D(uNoise, vec2((s - ph) / 40., vF.y / 40.)).b; col = mix(col, vec3(.72, .78, .84), e * min(f * 1.6, .85)); }
    // Jasna kreska lustra w rurze pelnej do polowy.
    float line = s < vT1.z ? y - vT1.w : y - vT2.y; if (line < 1.6 && line > 0.) col += .22;
  } else {
    float n = texture2D(uNoise, vec2((s - ph) / 120., vF.y / 70.)).r, m = texture2D(uNoise, vec2((s - ph * .75) / 60., hit.y / 45. + .5)).g;
    float d = clamp(vT0.w, 0., 1.1) * (.22 + 1.05 * smoothstep(.30, .78, n * .6 + m * .5));
    vec3 fog = mix(vec3(.50, .545, .60), vec3(.72, .64, .52), vT1.x) * (.50 + .5 * up);
    col = mix(wall, fog, clamp(d, 0., .88));
  }
  gl_FragColor = vec4(col, 1.);
  ${FINISH}
}` });
  m.uniforms.uFloor.value = c.M.floor;
  return still(new THREE.Mesh(g, m));
}

// ---- Woda w zbiornikach ----------------------------------------------------------------------------------------

/** Kazdy zbiornik to dwa prostokaty: czolo wody w plaszczyznie ciecia i jej lustro. */
export function makeWater(c) {
  const g = new THREE.InstancedBufferGeometry(), a = [], b = [], d = [], core = c.core;
  buffer(g, 'position', [-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0], 3); g.setIndex([0, 1, 2, 0, 2, 3]);
  for (const face of [0, 1]) for (const w of c.waters) {
    a.push(w.x, w.y0, w.y1, w.R); b.push(w.D ?? w.R, w.r, w.shape, face); d.push(w.at, w.group, w.glow ?? 0, w.inset ? w.inset[1] - w.x : 1e6);
  }
  instanced(g, 'aA', a, 4); instanced(g, 'aB', b, 4); instanced(g, 'aD', d, 4); g.instanceCount = c.waters.length * 2;
  const uCore = { value: new THREE.Vector4(core?.cx ?? 0, core?.cy ?? 0, core?.hw ?? 0, core?.hh ?? 0) };
  const m = new Shader({ side: THREE.DoubleSide, transparent: true, depthWrite: false, premultipliedAlpha: true, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, uniforms: own({ uCore }), vertexShader: /* glsl */`
attribute vec4 aA, aB, aD; ${HEAD}
varying vec3 vP; flat varying vec4 vA, vB, vD, vS; flat varying float vL, vC, vCher; flat varying vec3 vEye;
void main() {
  float cut = uCut[int(aD.y + .5)], R = aA.w, D = aB.x, shape = aB.z; vS = state(int(aD.x + .5));
  float top = shape > 2.5 ? aA.y + R : aA.z, low = shape > 2.5 ? aA.y - R : aA.y;
  // Basen otwarty od gory (ksztalt .25) ma lustro takze wtedy, gdy jest pelny.
  vL = min(uFloor - vS.x, top - (abs(shape - .25) < .1 ? .31 : 0.)); vec3 P = vec3(aA.x, 0., 0.);
  if (aB.w < .5) { P.x += position.x * R; P.y = mix(low, top, position.y * .5 + .5); P.z = cut + .02; if (cut > D - .5 || cut < -D + .5) P = vec3(0., -1e5, 0.); }
  else { P.x += position.x * R; P.z = position.y * D; P.y = vL; if (vL < low + .5 || vL > top - .3) P = vec3(0., -1e5, 0.); }
  vP = P; vA = aA; vB = aB; vD = aD; vC = cut; vCher = state(24).z * max(aD.z, 0.); vEye = (uInv * vec4(cameraPosition, 1.)).xyz;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.);
}`, fragmentShader: (K ? f => K.cienie.zbiornik(f, tier.phone) : f => f)(/* glsl */`
${HEAD}${LIGHT} uniform vec4 uCore, uFire; uniform vec3 uFireC; uniform vec2 uFireIn;
varying vec3 vP; flat varying vec4 vA, vB, vD, vS; flat varying float vL, vC, vCher; flat varying vec3 vEye;
bool inside(vec3 p) {
  float R = vA.w, D = vB.x, r = vB.y, x = p.x - vA.x;
  if (vB.z > 2.5) return length(vec2(x, p.y - vA.y)) < R && abs(p.z) < D;
  if (vB.z > .5 && vB.z < 1.5) { vec2 k = vec2(abs(x) - R, abs(p.y - (vA.y + vA.z) * .5) - (vA.z - vA.y) * .5) + r; return max(k.x, k.y) < r + 1e-4 && abs(p.z) < D && (min(k.x, k.y) < 0. || length(k) < r + 1e-4); }
  // Bryla obrotowa z zaokraglonymi koncami: os pionowa albo pozioma.
  float a = (vA.y + vA.z) * .5, h = (vA.z - vA.y) * .5; vec2 q = vB.z < .5 ? vec2(length(vec2(x, p.z)), abs(p.y - a)) : vec2(length(vec2(p.y - a, p.z)), abs(x)), e = vB.z < .5 ? vec2(R, h) : vec2(D, R);
  vec2 k = q - e + r; return q.x < e.x && q.y < e.y && (min(k.x, k.y) < 0. || length(k) < r);
}
void main() {
  if (!inside(vP) || vP.z > vC + .1 || abs(vP.x - vA.x) > vD.w) discard;
  vec3 V = normalize(vEye - vP), w = heat(vS.y) * (1. + .5 * uJasno); vec4 o;
  // Blekit Czerenkowa slabnie z odlegloscia od rdzenia.
  vec2 k = max(abs(vP.xy - uCore.xy) - uCore.zw, 0.); float near = exp(-length(k) / 34.) * vCher;
  // W obudowie wrze tylko nad stopem, ktory lezy pod reaktorem.
  float spot = vD.z < -.5 ? smoothstep(uCore.z * 2.6, uCore.z * .5, abs(vP.x - uCore.x) + abs(vP.z) * .6) : 1.;
  if (vB.w > .5) {
    vec2 u = vP.xz / 70.; float n = texture2D(uNoise, u + uTime * .013).a, m = texture2D(uNoise, u * 1.7 - uTime * .017).a, b = vS.z * spot;
    vec3 N = normalize(vec3((n - .5) * (.25 + b), 1., (m - .5) * (.25 + b))); if (V.y < 0.) N = -N;
    float f = .04 + .96 * pow(1. - max(dot(N, V), 0.), 5.);
    vec3 c = w * (uFill * .7 + uSunC * .09) + room(reflect(-V, N), .12) * f * 1.4 + vec3(.05, .3, 1.) * near * .5;
    c = mix(c, vec3(.75, .8, .85), clamp(b * 1.3, 0., .6) * smoothstep(.4, .7, n));
    o = vec4(c * .75, .62 + .3 * f); if (vC > 1e5) o *= mix(1., .40, min(abs(V.y) * 1.3, 1.));
  } else if (vP.y < vL) {
    float d = vL - vP.y, x = vP.x - vA.x;
    float n = texture2D(uNoise, vec2(vP.x / 120., vP.y / 90. - uTime * (.02 + vS.z * .15))).r;
    vec3 c = w * (.22 + .26 * exp(-d / 45.) + .14 * (n - .5)); float a = .55;
    if (vS.z * spot > .01) {
      float up = uTime * .55, e = texture2D(uNoise, vec2(vP.x / 62., vP.y / 74. - up)).b, f = texture2D(uNoise, vec2(vP.x / 34. + .4, vP.y / 44. - up * 1.3)).b;
      float rise = vD.z > .5 ? smoothstep(uCore.y - uCore.w, uCore.y + uCore.w, vP.y) * smoothstep(uCore.z * 1.5, uCore.z * .9, abs(vP.x - uCore.x)) : spot;
      float p = clamp(max(e, f * .8) * rise * smoothstep(0., .5, vS.z) * .85, 0., .62); c = mix(c, vec3(.62, .72, .82), p); a = mix(a, .72, p);
    }
    // Przed rdzeniem woda jest rzadsza, zeby bylo widac kasety i prety.
    if (vD.z > .5) { vec2 e = abs(vP.xy - uCore.xy) - uCore.zw; float q = smoothstep(4., -4., max(e.x, e.y)); a *= 1. - .62 * q; near *= 1. - .75 * q; }
    if (d < 2.) c += .20 * (1. - d / 2.);
    float r = uFire.w > 0. ? max(1. - length(vP - uFire.xyz) / uFire.w, 0.) * step(abs(vP.x - uFireIn.x), uFireIn.y) : 0.;
    o = vec4(c * a * (1. - .75 * r * min(uFireC.r, 1.)) + vec3(.015, .17, .80) * near * .42 + uFireC * mix(w * 1.5, vec3(1., .7, .5), .35) * r * r * (.14 + .34 * n), a);
  } else {
    float n = texture2D(uNoise, vec2(vP.x / 130. + uTime * .01, vP.y / 100. - uTime * .05)).r, a = clamp(vS.w, 0., 1.) * (.10 + .26 * smoothstep(.35, .75, n));
    // Nad stopionym rdzeniem para jest rzadka i rozowa od zaru.
    float q = vD.z > .5 && state(40).y > .01 ? smoothstep(700., 2300., state(40).z) : 0.; a *= 1. - .4 * q;
    o = vec4(mix(vec3(.70, .75, .80), vec3(.36, .13, .06), q) * a, a);
  }
  gl_FragColor = o;
  ${FINISH}
}`) });
  m.uniforms.uFloor.value = c.M.floor;
  const mesh = still(new THREE.Mesh(g, m)); mesh.renderOrder = 2;
  return mesh;
}

// ---- Rdzen -----------------------------------------------------------------------------------------------------

/** Rdzen: kasety z paliwem, bloki grafitu, kanaly CANDU albo kule, a do tego prety na wysokosci z modelu. */
export function makeCore(c) {
  const M = c.M, i = c.core; if (!i) return null;
  const s = new Solid(), cell = [], [nx, nz] = M.grid, W = 2 * i.hw, H = i.y1 - i.y0, r = random(5), home = M.find('vessel'), nb = isBlock(home) ? columns(i) : nx, pitch = W / nb;
  const put = (f, ...k) => { const n = s.n; f(); for (let v = n; v < s.n; v++) cell.push(...k); };
  const p0 = paint(0xffffff), R = i.hw * 1.02;
  const KIND = { fuel: 0, graphite: 1, channel: 2, pebble: 3, rod: 4, hex: 5 };
  // aCell: kolumna, rodzaj, srodek kasety x i z (albo y).
  if (M.fuel === 'heavy') {
    const p = W / nx; for (let a = 0; a < nx; a++) for (let b = 0; b < nz; b++) { const x = i.x0 + p * (a + 0.5), y = i.y0 + H / nz * (b + 0.5); if (Math.hypot(x - i.cx, y - i.cy) > i.hw + 3) continue; put(() => s.cyl([x, y, -98], [x, y, 98], p * 0.40, p0, { n: 16 }), a, KIND.channel, x, y); }
    // Prety wchodza miedzy kanaly z gory.
    for (let a = 2; a < nx; a += 3) for (const z of [-22, -58]) { const x = i.x0 + p * a; put(() => s.box([x - 1.6, i.y0, z - 5], [x + 1.6, i.y1, z + 5], p0), a, KIND.rod, x, z); }
  } else if (M.fuel === 'pebble') {
    const q = 4.4, k = [];
    for (let y = i.y0 + q; y < i.y1 - q; y += q * 1.72) for (let x = i.x0 + q; x <= i.x1 - q + 0.1; x += q * 2.02) for (const z of [-q * 0.75, -q * 2.35]) { const X = x + (r() - 0.5) * 2.4, Y = y + (r() - 0.5) * 2; if (Math.hypot(X - i.cx, z) < i.hw - q * 0.6) k.push([X, Y, z]); }
    for (const [x, y, z] of k) put(() => s.ball([x, y, z], q, p0, { n: 9, m: 6 }), Math.min(nx - 1, Math.max(0, Math.floor((x - i.x0) / W * nx))), KIND.pebble, x, y);
  } else if (M.fuel === 'rocket') {
    const q = i.hh / 5.2; for (let a = -6; a <= 6; a++) for (let b = -6; b <= 6; b++) { const y = i.cy + (a + b / 2) * q * 1.9 * 0.94, z = b * q * 1.9 * 0.82 - q * 0.9; if (Math.hypot(y - i.cy, z) > i.hh - q * 0.7) continue; put(() => s.cyl([i.x0, y, z], [i.x1, y, z], q * 0.93, p0, { n: 6 }), Math.min(nx - 1, Math.floor((y - i.y0) / (2 * i.hh) * nx)), KIND.hex, y, z); }
  } else {
    const p = pitch, block = M.fuel === 'rbmk', e = block ? 0.485 : 0.43, rim = block ? M.find('vessel')?.inner?.rim ?? 0 : 0, half = block ? Math.ceil(nb / 2) - 0.5 : Math.ceil(nb / 2);
    for (let a = 0; a < nb; a++) for (let b = -half; b < half; b++) {
      const x = i.x0 + p * (a + 0.5), z = (b + 0.5) * p; if (Math.hypot(x - i.cx, z) > R) continue;
      put(() => s.box([x - p * e, i.y0 - rim, z - p * e], [x + p * e, i.y1 + rim, z + p * e], p0), Math.min(nx - 1, Math.floor((a + 0.5) / nb * nx)), block ? KIND.graphite : KIND.fuel, x, z);
    }
    // W RBMK prety maja wlasne kanaly miedzy kanalami z woda, a pod kazdym wisi grafitowa koncowka.
    if (block) for (let a = 2; a < nb - 1; a += 3) for (const b of [0, -3, -6]) {
      const x = i.x0 + p * (a + 0.5), z = b * p + 0.01, q = p * 0.24; if (Math.hypot(x - i.cx, z) > R - p) continue; const n = Math.min(nx - 1, Math.floor((a + 0.5) / nb * nx));
      put(() => s.cyl([x, i.y0, z], [x, i.y1, z], q, p0, { n: 10 }), n, KIND.rod, x, z); if (M.find('vessel')?.inner?.tips) put(() => { s.cyl([x, i.y0 - H * 0.82, z], [x, i.y0 - H * 0.18, z], q, p0, { n: 10 }); s.cyl([x, i.y0 - H * 0.18, z], [x, i.y0, z], 0.8, p0, { n: 5 }); }, n, KIND.rod, x, z);
    } else if (c.zgodna && !M.below) {
    // Prety jak na schemacie: jeden w kazdej szczelinie miedzy kasetami, a nad nim cienki trzon az do pokrywy.
    const L = Math.max(10, (home ? home.y1 - i.y1 : 0) + 24 - H); for (let a = 0; a + 1 < nx; a++) for (let b = 0; b > -nx / 2; b -= 2) { const x = i.x0 + p * (a + 1), z = b * p - 0.01, q = p * 0.15; if (Math.hypot(x - i.cx, z) > R - p * 0.5) continue; put(() => { s.box([x - q, i.y0, z - q], [x + q, i.y1, z + q], p0); s.box([x - q * 0.4, i.y1, z - q * 0.4], [x + q * 0.4, i.y1 + L, z + q * 0.4], p0); }, a, KIND.rod, x, z); }
    } else {
    // Prety: krzyzaki od dolu w BWR, peczki od gory w pozostalych.
    const step = M.fuel === 'pwr' || M.fuel === 'sub' ? 3 : nx > 20 ? 5 : nx < 8 ? 2 : 3;
    for (let a = 1; a < nx; a += step) for (let b = -Math.ceil(nx / 2) + 1; b <= 1; b += step) {
      const x = i.x0 + p * (a + (M.below ? 1 : 0.5)), z = (b > 0 ? 0 : b) * p - (M.below ? 0 : 0) - 0.01; if (Math.hypot(x - i.cx, z) > R - p) continue;
      put(() => { const q = M.below ? p * 0.82 : p * 0.26; s.box([x - q, i.y0, z - 0.9], [x + q, i.y1, z + 0.9], p0); s.box([x - 0.9, i.y0, z - q], [x + 0.9, i.y1, z + q], p0); }, a, KIND.rod, x, z);
    }
    }
  }
  const g = s.geometry(); buffer(g, 'aCell', cell, 4);
  for (const n of ['aTint', 'aSkin']) g.deleteAttribute(n);
  const h = c.hala, m = new Shader({ side: THREE.DoubleSide, defines: h ? { HALA: h.at, GRUP: h.groups } : {}, uniforms: own({ uBox: { value: new THREE.Vector4(i.x0, i.y0, W, H) }, uGrid: { value: new THREE.Vector4(nx, nz, M.cells, M.below ? 1 : -1) }, uPitch: { value: M.fuel === 'heavy' ? W / nx * 0.4 : pitch }, uPile: { value: new THREE.Vector4(isBlock(home) ? home.at : -1, i.y0 - 8.5, i.y1 + 8.5, 0) } }), vertexShader: /* glsl */`
attribute vec4 aCell; ${HEAD}
uniform vec4 uBox, uGrid;
varying vec3 vP, vN; varying vec2 vUv; flat varying vec4 vC; flat varying vec3 vEye;
void main() {
  vec3 P = position; int kind = int(aCell.y + .5);
  if (kind == 4) { int o = int(uGrid.z + uGrid.x * uGrid.y * 4. + aCell.x + .5); P.y -= uGrid.w * uBox.w * (1. - clamp(state(o)[o & 3], 0., 1.)); }
  vP = P; vN = normal; vUv = aUv(); vC = aCell; vEye = (uInv * vec4(cameraPosition, 1.)).xyz;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.);
}`.replace('vUv = aUv();', 'vUv = position.xy;'), fragmentShader: (K ? K.cienie.rdzen : f => f)(/* glsl */`
${HEAD}${LIGHT} uniform vec4 uBox, uGrid, uPile; uniform float uPitch, uRuin;
varying vec3 vP, vN; varying vec2 vUv; flat varying vec4 vC; flat varying vec3 vEye;
vec4 cell(float col, float v) {
  float y = clamp(v * uGrid.y - .5, 0., uGrid.y - 1.), a = floor(y), b = min(a + 1., uGrid.y - 1.); int o = int(uGrid.z + col * uGrid.y * 4. + .5);
  return mix(state(o + int(a) * 4), state(o + int(b) * 4), y - a);
}
#ifdef HALA
${WYPALENIE}
// Wypalenie kasety z tej kolumny; ponizej zera kasety nie ma, bo wisi na haku albo stoi w basenie.
float zuzycie(float col) { int o = HALA + 124 + int((col + .5) * float(GRUP) / uGrid.x); return state(o)[o & 3]; }
#endif
void main() {
  float cut = uCut[2]; if (vP.z > cut) discard;
  int kind = int(vC.y + .5); if (kind == 4 && uPile.x > 0. && (vP.y < uPile.y || vP.y > uPile.z)) discard; bool cap = !gl_FrontFacing && cut < 1e5;
  vec3 P = vP, N = normalize(vN); if (!gl_FrontFacing) N = -N;
  if (cap) { P = vEye + (vP - vEye) * (cut - vEye.z) / min(vP.z - vEye.z, -.001); N = vec3(0., 0., 1.); }
  vec3 V = normalize(vEye - P); float v = clamp((P.y - uBox.y) / uBox.w, 0., 1.);
  vec4 k = kind == 5 ? cell(vC.x, clamp((P.x - uBox.x) / uBox.z, 0., 1.)) : cell(vC.x, v);
  float lit_ = max(k.x, 0.), wet = 1. - k.w; vec3 col = vec3(.20, .21, .22), glow = vec3(0.);
  float rough = .4, metal = .7;
  vec3 hot = vec3(1., .22, .03) * smoothstep(750., 1600., k.y) * 1.4 + vec3(1., .75, .35) * smoothstep(1700., 2700., k.y) * 2.;
  vec3 blue = mix(vec3(.02, .18, .95), vec3(.12, .50, 1.), lit_) * lit_ * wet * .8;
  if (kind == 0 || kind == 1) {
    float a = abs(N.x) > .5 ? P.z - vC.w : P.x - vC.z, u = a / uPitch + .5;
    if (kind == 0) {
      // Prety paliwowe z siatkami dystansowymi.
      float n = 5., f = fract(u * n) * 2. - 1., g = step(.93, fract(v * 6. + .5)); N = normalize(N + (abs(N.x) > .5 ? vec3(0., 0., 1.) : vec3(1., 0., 0.)) * f * .9 * (1. - g));
      col = mix(vec3(.30, .29, .27), vec3(.46, .45, .42), g); glow = blue * (.22 + 2.6 * smoothstep(.45, 1., abs(f))) * (1. - .75 * g) + hot;
#ifdef HALA
      float z = zuzycie(vC.x); if (z < -.5) discard; if (state(HALA).y > .5) { vec3 b = pow(wypalenie(z), vec3(2.2)); col = mix(b * (.55 + .45 * (1. - abs(f))), vec3(.36, .42, .5), g); glow = b * .10 * (1. - g); metal = .1; }
#endif
    } else {
      float j = max(smoothstep(.06, .0, u), smoothstep(.94, 1., u)), b = smoothstep(.985, 1., fract(v * 6.)); col = mix(vec3(.075, .078, .085), vec3(.110, .068, .055), uJasno) * (1. - .6 * max(j, b)); rough = .7; metal = 0.;
      // Kanal w srodku bloku: rura, a w niej paliwo.
      float c = smoothstep(.20, .17, abs(u - .5)), q = smoothstep(.12, .08, abs(u - .5));
      if (uPile.x > 0.) {
        if (abs(N.z) > .5) {
        // Woda plynie tylko w kanale: od dolu czysta, a im wyzej, tym wiecej w niej pary. Grafit dookola jest suchy.
        q = smoothstep(.075, .05, abs(u - .5)); float in_ = smoothstep(.155, .135, abs(u - .5)); vec4 h = state(int(uPile.x + .5)); vec3 w = heat(h.y * (.88 + .12 * v));
        float go = clamp(state(32).x / 140., 0., 1.2), e = texture2D(uNoise, vec2((P.x + P.z) / 26., P.y / 60. - uTime * (.05 + .55 * go))).b, f = clamp(k.z * 1.3, 0., .95) * smoothstep(.62 - .5 * k.z, .95 - .35 * k.z, e + .35 * k.z);
        col = mix(col, vec3(.34, .35, .36), c); vec3 wat = mix(w * (.26 + .22 * e), vec3(.55, .62, .70), f); col = mix(col, mix(vec3(.05, .05, .055), wat, wet), in_); glow = wat * in_ * wet * .30 + blue * q * 1.5 + hot * c;
        col = mix(col, vec3(.40, .42, .44), q * .8); rough = mix(rough, .35, c); }
      } else if (abs(N.y) < .5) { col = mix(col, vec3(.32, .33, .34), c); glow = blue * q * 2.4 + hot * c; }
    }
  } else if (kind == 2) {
    vec2 d = (P.xy - vC.zw) / uPitch; float q = length(d); col = vec3(.42, .42, .41);
    if (cap) { float a = atan(d.y, d.x), f = 0.; for (int i = 0; i < 3; i++) { float n = i == 0 ? 6. : i == 1 ? 11. : 1., e = i == 0 ? .33 : i == 1 ? .62 : 0.; float b = (floor(a / 6.2832 * n) + .5) / n * 6.2832; f = max(f, smoothstep(.16, .10, length(d - e * vec2(cos(b), sin(b))))); }
      col = mix(vec3(.08, .1, .13), vec3(.5, .48, .42), f); col = mix(col, vec3(.55, .09, .05), smoothstep(.84, .87, q)); glow = blue * f * 1.6 + hot * f; metal = .2; }
    else glow = blue * .35 + hot * .4;
  } else if (kind == 3) { col = vec3(.12, .12, .13); rough = .55; metal = 0.; float t = smoothstep(650., 1150., k.y); glow = vec3(1., .20, .03) * (.20 + t * 1.4) * lit_ + hot; }
  else if (kind == 4) { float b = step(.5, fract((vUv.x + vUv.y) / 9.)); col = mix(vec3(.02), vec3(.75, .48, .03), b); metal = 0.; rough = .5; glow = vec3(.02, .1, .35) * uCutGlow() * smoothstep(uBox.w * .35 + 20., 0., P.y - uBox.y - uBox.w);
    // Na schemacie prety sa zolte, tez w RBMK.
    if (uJasno > .5 && uPile.x > 0.) { col = vec3(.92, .62, .035); glow = col * .30; }
    if (uJasno > .5 && uPile.x < 0.) { bool t = vUv.y > uBox.y + uBox.w + .5; col = vec3(.92, .62, .035) * (t ? .55 : 1.); glow = col * (t ? .12 : .34); metal = 0.;
#ifdef HALA
      if (t && state(HALA).y > .5) discard;
#endif
    } }
  else { col = vec3(.14, .13, .13); metal = .1; glow = vec3(1., .32, .06) * lit_ * 1.1 + vec3(1., .7, .35) * lit_ * lit_ * .6; }
  if (kind == 4 && uPile.x > 0. && vUv.y < uBox.y - .5) { col = vec3(.17, .175, .185); rough = .75; glow = vec3(0.); }
  if (k.x < 0. && kind != 3) {
    // Stopione paliwo splywa: zostaja nadgryzione resztki, na brzegach swiecace najmocniej.
    float n = texture2D(uNoise, P.xy / 74. + vec2(P.z * .013, 0.)).r + .22 * (texture2D(uNoise, P.xy / 22. + P.z * .02).a - .5), e = .53 - .16 * state(40).y + (kind == 4 ? .10 : 0.) - .12 * smoothstep(.35, .0, v); if (n > e) discard;
    float t = clamp((k.y - 700.) / 1900., 0., 1.), b = smoothstep(.10, .0, e - n); col = vec3(.09, .065, .055); rough = .95; metal = 0.;
    glow = mix(vec3(.75, .07, .008), vec3(1.15, .42, .07), t * (.35 + .65 * b)) * (.25 + .75 * t) * (.45 + .9 * b);
  }
  if (uRuin > 0.) {
    // Rozerwany rdzen: zostaly polamane kikuty, a w szczelinach miedzy nimi zar.
    vec2 b = floor((kind == 1 ? vC.zw : P.xz) / uPitch + .5); float h = fract(sin(dot(b, vec2(12.9898, 78.233))) * 43758.5453), n = texture2D(uNoise, P.xy / 40. + P.z * .03).a;
    float top = mix(1.05, .06 + .26 * h, uRuin) + (n - .5) * .10; if (kind == 4 || v > top) discard;
    float e = smoothstep(.12, .0, top - v); col *= .6; glow = vec3(.80, .085, .010) * (.10 + .9 * e) * (.35 + 1.1 * n);
  }
  vec3 o = lit(col, N, V, rough, metal, uFill * .8 + .05, shade(P, N));
  gl_FragColor = vec4(o + glow, 1.);
  ${FINISH}
}`.replace('uCutGlow()', 'state(24).z')) });
  m.uniforms.uFloor.value = M.floor;
  return c.pile = still(new THREE.Mesh(g, m));
}

// ---- Para nad chlodnia, krople, lampki i plomien -----------------------------------------------------------------

/** `o` zmienia tor klebow: tak samo wyglada para ogladana od srodka chlodni (`chlodnia.js`). `miekka` zostawia mgle takze w low-poly, bo z bliska bryly wygladaja jak glazy. */
export function makePlume(c, o = {}) {
  if (!c.plume) return null;
  const g = new THREE.InstancedBufferGeometry(), r = random(3), a = [], N = o.ile ?? 54, p = c.plume;
  buffer(g, 'position', [-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0], 3); g.setIndex([0, 1, 2, 0, 2, 3]);
  for (let k = 0; k < N; k++) a.push(k / N, r(), r(), r());
  instanced(g, 'aA', a, 4); g.instanceCount = N;
  const m = new Shader({ transparent: true, depthWrite: false, uniforms: own({ uFrom: { value: new THREE.Vector4(p.x, p.y, 0, p.R) } }), vertexShader: /* glsl */`
attribute vec4 aA; ${HEAD} uniform vec4 uFrom;
varying vec2 vQ; varying float vA; varying float vH; flat varying vec4 vR; varying vec3 vP; flat varying vec3 vEye;
void main() {
  vec3 eye = (uInv * vec4(cameraPosition, 1.)).xyz; float t = fract(aA.x + uTime * ${o.tempo ?? '.017'}), k = t * t, R = uFrom.w, S = clamp(state(8).x, 0., 1.4) * smoothstep(-uFrom.w * 1.3, -uFrom.w * .7, uCut[3]);
  float q = 6.283 * aA.y, d = sqrt(aA.z) * R * ${o.daleko ?? '(.62 + t * 1.1)'};
  vec3 C = uFrom.xyz + ${o.tor ?? 'vec3(cos(q) * d, -46. + 330. * t, sin(q) * d) + vec3(190. * k + 14. * sin(uTime * .23 + aA.w * 9.) * t, 0., -70. * k)'};
  float r = ${o.promien ?? 'R * (.62 + 1.25 * t) * (.8 + .4 * aA.w)'};
  vec3 f = normalize(eye - C), x = normalize(cross(vec3(0., 1., 0.), f)), y = cross(f, x); float a = 6.283 * aA.w + uTime * .05 * (aA.z - .5), co = cos(a), si = sin(a);
  vec3 P = C + (x * (position.x * co - position.y * si) + y * (position.x * si + position.y * co)) * r;
  vQ = position.xy; vA = S * smoothstep(0., .12, t) * pow(1. - t, 1.5) * .42; vH = t; vR = aA; vP = P; vEye = eye;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.); if (S < .01) gl_Position = vec4(2., 2., 2., 1.);
}`, fragmentShader: (K && !o.miekka ? K.cienie.para : f => f)(/* glsl */`
${HEAD}${LIGHT} uniform vec4 uFrom; uniform vec3 uAir;
varying vec2 vQ; varying float vA; varying float vH; flat varying vec4 vR; varying vec3 vP; flat varying vec3 vEye;
void main() {
  float d = length(vQ), n = texture2D(uNoise, vQ * .27 + vR.yz + uTime * .004).r, m = texture2D(uNoise, vQ * .7 + vR.wy - uTime * .009).a;
  float a = smoothstep(1., .25, d + (n - .5) * .9 + (m - .5) * .35) * vA;
  // Ponizej korony para jest w kominie: widac ja tylko w srodku i tylko za plaszczyzna ciecia.
  if (vP.y < uFrom.y && (vP.z > uCut[3] || length(vP.xz - uFrom.xz) > uFrom.w - 2.)) discard;
  if (a < .004) discard;
  vec3 N = normalize(vec3(vQ, .7)); float l = clamp(.55 + .30 * vQ.y + .22 * (n - .5) * 3. - .20 * vQ.x, 0., 1.);
  vec3 col = mix(vec3(.20, .25, .34), vec3(.92, .89, .86), l) * (1. - .25 * vH) * uAir;
  gl_FragColor = vec4(col, a);
  ${FINISH}
}`) });
  if (!o.miekka) K?.klab(g, m); const mesh = still(new THREE.Mesh(g, m)); mesh.renderOrder = 5;
  return mesh;
}

export function makeDrops(c) {
  const d = c.drops; if (!d) return null;
  const g = new THREE.InstancedBufferGeometry(), r = random(11), a = [], N = 900;
  buffer(g, 'position', [-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0], 3); g.setIndex([0, 1, 2, 0, 2, 3]);
  const R = d.R(d.y1 - 8);
  for (let k = 0; k < N; k++) { const q = TAU * r(), e = Math.sqrt(0.02 + 0.98 * r()) * R; a.push(d.x + e * Math.cos(q), e * Math.sin(q), r(), 0.75 + 0.5 * r()); }
  instanced(g, 'aA', a, 4); g.instanceCount = N;
  const m = new Shader({ transparent: true, depthWrite: false, uniforms: own({ uSpan: { value: new THREE.Vector2(d.y0, d.y1) } }), vertexShader: /* glsl */`
attribute vec4 aA; ${HEAD} uniform vec2 uSpan; varying float vA; varying vec2 vQ;
void main() {
  vec3 eye = (uInv * vec4(cameraPosition, 1.)).xyz; float t = fract(aA.z + uTime * .55 * aA.w), on = step(.01, state(12).w) * step(aA.y, uCut[3] - 2.);
  vec3 C = vec3(aA.x, mix(uSpan.y, uSpan.x, t * (.55 + .45 * t)), aA.y), f = normalize(vec3(eye.x - C.x, 0., eye.z - C.z)), x = vec3(f.z, 0., -f.x);
  vec3 P = C + x * position.x * 1.15 + vec3(0., position.y * (4. + 7. * t), 0.); vQ = position.xy; vA = on * smoothstep(0., .06, t);
  gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.); if (on < .5) gl_Position = vec4(2., 2., 2., 1.);
}`, fragmentShader: /* glsl */`
precision highp float; varying float vA; varying vec2 vQ;
void main() { float a = (1. - abs(vQ.x)) * (1. - vQ.y * vQ.y) * vA; gl_FragColor = vec4(vec3(.42, .68, .95), a * .75); ${FINISH} }` });
  const mesh = still(new THREE.Mesh(g, m)); mesh.renderOrder = 3;
  return mesh;
}

/** Lampki przy pompach i zaworach: zielona pracuje, zolta czeka, czerwona zamkniete albo zepsute. */
export function makeLeds(c) {
  if (!c.leds.length) return null;
  const g = new THREE.InstancedBufferGeometry(), s = new THREE.SphereGeometry(1, 10, 7);
  g.index = s.index; g.setAttribute('position', s.attributes.position); instanced(g, 'aA', c.leds.flat(), 4); g.instanceCount = c.leds.length;
  const m = new Shader({ uniforms: own({ uSize: { value: c.H * 0.11 } }), vertexShader: /* glsl */`
attribute vec4 aA; ${HEAD} uniform float uSize; flat varying float vL; varying vec3 vN;
void main() { int o = int(aA.w + .5); vL = state(o)[o & 3]; vN = position; gl_Position = projectionMatrix * modelViewMatrix * vec4(aA.xyz + position * uSize, 1.); if (vL < .5 || aA.z > uCut[3] + 14.) gl_Position = vec4(2., 2., 2., 1.); }`, fragmentShader: /* glsl */`
flat varying float vL; varying vec3 vN;
void main() { vec3 c = vL < 1.5 ? vec3(.04, .95, .28) : vL < 2.5 ? vec3(1., .62, .03) : vec3(1., .05, .03); gl_FragColor = vec4(c * (1.1 + .7 * vN.y), 1.); ${FINISH} }` });
  return still(new THREE.Mesh(g, m));
}

export function makeFlame(c) {
  const f = c.flame; if (!f) return null;
  const s = new Solid(), n = 30, loop = [];
  for (let k = 0; k <= n; k++) { const t = k / n; loop.push([f.r0 + (f.r1 - f.r0) * Math.sin(Math.min(1, t * 1.6) * Math.PI / 2) * (1 + 0.25 * t), f.x + (f.x1 - f.x) * 1.7 * t]); }
  s.revolve([[0.01, f.x], ...loop, [0.01, f.x + (f.x1 - f.x) * 1.7]], paint(0xffffff), { o: [0, f.y, 0], axis: 'x', n: 48, crease: 80 });
  const g = s.geometry(), m = new Shader({ transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, side: THREE.DoubleSide, uniforms: own({ uFrom: { value: new THREE.Vector4(f.x, f.y, (f.x1 - f.x) * 1.7, f.r1) } }), vertexShader: /* glsl */`
${HEAD} varying vec3 vP, vN; flat varying vec3 vEye; void main() { vP = position; vN = normal; vEye = (uInv * vec4(cameraPosition, 1.)).xyz; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }`, fragmentShader: /* glsl */`
${HEAD} uniform vec4 uFrom; varying vec3 vP, vN; flat varying vec3 vEye;
void main() { if (vP.z > uCut[3] && vP.x < uFrom.x + uFrom.z * .58) discard; float t = (vP.x - uFrom.x) / uFrom.z, k = abs(dot(normalize(vN), normalize(vEye - vP))); float n = texture2D(uNoise, vec2(t * 2. - uTime * 1.6, atan(vP.z, vP.y - uFrom.y) * .5)).g; float p = clamp(state(0).y, 0., 1.2); gl_FragColor = vec4(mix(vec3(.75, .85, 1.), vec3(.30, .38, 1.), t) * k * k * (1. - t) * (.5 + n) * .45 * p, 1.); ${FINISH} }` });
  const mesh = still(new THREE.Mesh(g, m)); mesh.renderOrder = 4;
  return mesh;
}
