// Lekki wyglad dla telefonu: male shadery, swiatlo rozproszone liczone na procesorze (`bake.js`) i faktury z gotowego pliku.
// Karta graficzna telefonu dostaje tylko zwykle rysowanie: zadnych wypiekow, liczonych faktur, odczytow ani obrysu przekroju.
import * as THREE from 'three';
import { Shader, tier } from './tier.js';
import { shared, fate, dziury, OTWORY, DZIURY, WYPALENIE, Light, PLACE, STATE, FINISH } from './look.js';
import { K } from './styl.js';

// ---- Bryly -----------------------------------------------------------------------------------------------------

/** Mnozniki barw zapisanych w bajtach: `bake.js` pisze pierwiastek, a shader podnosi do kwadratu. */
export const RANGE = { sky: 2, lamp: 8 };
const VERT = () => /* glsl */`
#ifdef PARTS
${PLACE}
#else
attribute vec4 aSkin; uniform float uCut[9];
const float flown = 0.;
float place(inout vec3 P, inout vec3 N) { return uCut[int(aSkin.w + .5)]; }
#endif
attribute vec2 aUv; attribute vec4 aTint, aBake, aLamp;
#ifdef MOVING
attribute vec4 aMove;
${STATE}${WYPALENIE}
float one(float at) { int o = int(at + .5), k = o & 3; vec4 v = state(o); return k == 0 ? v.x : k == 1 ? v.y : k == 2 ? v.z : v.w; }
#endif
uniform mat4 uInv; uniform float uLamps; uniform vec3 uAmb;
varying vec3 vP, vN, vEye; varying vec2 vUv; varying vec4 vTint, vBake, vSkin; varying vec2 vCut;
void main() {
  vec3 P = position, N = normal;
#ifdef MOVING
  if (aMove.z > 4.5) { vec4 q = state(int(aMove.w + .5)); P.x += q.x; if (aMove.z > 6.5) P.y = mix(q.y, q.w, P.y); else P.y += q.y; if (q.z < .5) P = vec3(0., -1e5, 0.); } else if (aMove.z > -.5) {
    float s = one(aMove.w), t = aMove.z > 2.5 && aMove.z < 3.5 ? one(aMove.w + 1.) : s, c = cos(t), d = sin(t); mat2 r = mat2(c, d, -d, c);
    if (aMove.z < .5) { P.yz = r * (P.yz - vec2(aMove.y, 0.)) + vec2(aMove.y, 0.); N.yz = r * N.yz; }
    else if (aMove.z < 1.5) { P.xy = r * (P.xy - aMove.xy) + aMove.xy; N.xy = r * N.xy; }
    else if (aMove.z > 3.5) { vec2 o = vec2(aMove.x, 0.); P.xz = r * (P.xz - o) + o; N.xz = r * N.xz; }
    else { if (aMove.z > 2.5) { P.xy = r * (P.xy - aMove.xy) + aMove.xy; N.xy = r * N.xy; } P.y += s; }
  }
#endif
  float cut = place(P, N); vP = P; vN = N; vUv = aUv; vTint = vec4(pow(aTint.rgb, vec3(2.2)) * mix(1., .58, flown), aTint.a); vSkin = aSkin;
#ifdef MOVING
  if (aMove.z > 5.5 && aMove.z < 6.5) vTint.rgb = pow(wypalenie(state(int(aMove.w + .5)).w), vec3(2.2)) * vTint.r;
#endif
  vBake = vec4(aBake.rgb * aBake.rgb * ${RANGE.sky.toFixed(1)} * uAmb + aLamp.rgb * aLamp.rgb * ${RANGE.lamp.toFixed(1)} * uLamps, aLamp.a); vCut = vec2(cut, aBake.a);
  vEye = (uInv * vec4(cameraPosition, 1.)).xyz; gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.);
}`;
const cien = odczyt => /* glsl */`#ifdef SHADE
uniform highp sampler2DShadow uShade; uniform mat4 uShadeM; uniform float uTexel;
float sunlit(vec3 P, vec3 N) {
  vec3 c = (uShadeM * vec4(P + N * 2.6, 1.)).xyz; if (max(abs(c.x - .5), abs(c.y - .5)) > .5) return 1.; c.z = min(c.z - .0012, .9999);
  return ${odczyt};
}
#endif`;
/** Zwykly wyglad ma miekki brzeg cienia z dwoch odczytow, a low-poly ostry z jednego. */
const CIEN = cien('.5 * (texture(uShade, c + vec3(.45 * uTexel, .25 * uTexel, 0.)) + texture(uShade, c - vec3(.45 * uTexel, .25 * uTexel, 0.)))');
const FRAG = () => /* glsl */`
uniform vec3 uSun, uSunC, uFill, uGlow, uFireC, uFlash, uHaze, uGround; uniform vec4 uFire, uVeil; uniform vec2 uFireIn; uniform float uLamps, uUnit;
varying vec3 vP, vN, vEye; varying vec2 vUv; varying vec4 vTint, vBake, vSkin; varying vec2 vCut;
#ifdef TEX
precision highp sampler2DArray; uniform sampler2DArray uDetail; uniform vec4 uBurn;
float tile(int t) { return t < 5 ? (t < 2 ? (t == 0 ? 96. : 72.) : t == 2 ? 46. : t == 3 ? 120. : 150.) : t < 9 ? (t == 5 ? 90. : t == 6 ? 110. : t == 7 ? 190. : 90.) : t == 9 ? 60. : t == 10 ? 80. : t == 11 ? 48. : 60.; }
#endif
${CIEN}
${DZIURY}
// Czolo ciecia ma barwy muzealnego przekroju, takie same jak na komputerze.
vec3 section(int tex, vec3 col) { return tex == 1 || tex == 10 || tex == 11 ? vec3(.50, .44, .355) : tex == 2 || tex == 8 ? vec3(.42, .34, .20) : tex == 9 ? vec3(.16, .17, .19) : tex == 3 ? vec3(.20, .060, .046) : col; }
void main() {
  float cut = vCut.x; if (vP.z > cut) discard;
  int tex = int(vSkin.z + .5); bool cap = !gl_FrontFacing && cut < 1e5;
#ifdef OTWORY
  if (vSkin.w < 1.5 && dziura(cap ? vEye + (vP - vEye) * (cut - vEye.z) / min(vP.z - vEye.z, -.001) : vP)) discard;
#endif
  vec3 P = vP, N = normalize(vN), col = vTint.rgb, amb = vBake.rgb; vec2 uv = vUv;
  float rough = vSkin.x / 255., metal = vSkin.y / 255., glow = vBake.a, sun = vCut.y; if (!gl_FrontFacing) N = -N;
  if (cap) { P = vEye + (vP - vEye) * (cut - vEye.z) / min(vP.z - vEye.z, -.001); N = vec3(0., 0., 1.); uv = P.xy; col = section(tex, col); rough = .62; metal = 0.; amb = uFill * .95; glow = 0.; sun = 1.; if (tex == 3) tex = 0; }
  bool pane = !cap && vTint.a > .25 && vTint.a < .45; float on = uLamps, k = 1., dead = 0.; if (pane) on = smoothstep(.55, .95, uLamps);
#ifdef TEX
  vec4 d = texture(uDetail, vec3(uv / (tile(tex) * uUnit * .05), float(tex))); k = 2. * d.r;
  if (!cap && vSkin.w < .5 && (tex == 1 || tex == 2 || tex == 8)) {
    float up = step(.5, abs(N.y)); vec3 g = texture(uDetail, vec3(mix(vec2(P.x + P.z * .83, P.y), P.xz, up) / vec2(150., mix(1500., 210., up)), 13.)).rgb;
    float wet = smoothstep(.50, .78, g.g), low = (1. - up) * exp(-max(P.y, 0.) / 26.); col *= mix(1., .74, wet * .55) * (.82 + .36 * g.b) * mix(1., .60, low * (.4 + .9 * g.b));
  }
  if (uBurn.w > 0.) { vec3 g = texture(uDetail, vec3(vec2(P.x + P.z * .7, P.y * .6) / 520., 13.)).rgb; dead = uBurn.w * smoothstep(uBurn.z, uBurn.z * .30, distance(P * vec3(1., .85, 1.), vec3(uBurn.x, uBurn.y * .85, 0.)) + (g.r - .5) * uBurn.z * .7); col *= mix(1., .08 + .22 * g.g, dead); rough = mix(rough, .92, dead); metal *= 1. - dead; amb *= 1. - .72 * dead; }
  rough = clamp(rough + (d.g - .5) * .9, .08, 1.);
#endif
  if (!cap && vTint.a > 0. && vTint.a < .92) col = pane ? mix(vec3(.010, .015, .020), col, on) : col * mix(.10, 1., on);
  col *= k;
#ifdef SHADE
  if (!cap && dot(N, uSun) > 0.) sun = sunlit(P, N);
#endif
  vec3 V = normalize(vEye - P), F = mix(vec3(.04), col, metal), H = normalize(V + uSun), R = reflect(-V, N); float nl = max(dot(N, uSun), 0.), a = max(rough * rough, .03), q = max(dot(N, H), 0.), e = q * q * (a * a - 1.) + 1., nv = max(dot(N, V), 0.);
  // Odbicie otoczenia: ziemia, pas przy horyzoncie i ciemniejsze niebo nad nim.
  vec3 round = mix(uGround, uHaze * mix(vec3(1.), vec3(.42, .58, .86), sqrt(max(R.y, 0.))), smoothstep(-.06 - rough, .06 + rough, R.y)); float open = clamp(dot(amb, vec3(1.1)), 0., 1.);
  vec3 o = col * (1. - metal) * (amb + uSunC * nl * sun * .3183) + F * uSunC * nl * sun * min(a * a / (3.1416 * e * e) * .25 / (a + .1), 5.);
  o += round * (F + (1. - rough) * (pane ? .5 : .12) * pow(1. - nv, 4.)) * mix(.25, 1.1, open) * (1. - .45 * rough);
  o += col * (1. - metal * .6) * uGlow * glow + col * uFlash * (.35 + .65 * max(N.y, 0.));
  if (uFire.w > 0.) { vec3 f = uFire.xyz - P; float r = length(f), w = max(1. - r / uFire.w, 0.) * step(length(P.xz - vec2(uFireIn.x, 0.)), uFireIn.y); o += (col + .06 * metal) * uFireC * w * w * (.25 + .75 * max(dot(N, f / max(r, 1.)), 0.)); }
  if (!cap) o += vTint.rgb * vTint.a * 5. * (vTint.a > .92 ? .30 + 1.25 * smoothstep(.72, 1.32, k) : on * on * step(dead, .30));
  if (uVeil.w > 0.) o = mix(uVeil.rgb, o, exp(-distance(vEye, P) * uVeil.w));
  gl_FragColor = vec4(o, 1.);
  ${FINISH}
}`;

/** Material bryl w telefonie; `on` mowi, ktore stopnie juz dzialaja (`climb.js`). */
export function solid(moving, on, haze) {
  const defines = { ...(on.has('ruch') && { PARTS: 1, ...(moving && { MOVING: 1 }) }), ...(on.has('faktury') && (K ? { FARBA: 1 } : { TEX: 1 })), ...(on.has('cienie') && { SHADE: 1 }), ...(dziury.sa && { OTWORY }) };
  const m = new Shader({ vertexShader: K ? K.cienie.wierzcholkiTelefonu(VERT()) : VERT(), fragmentShader: K ? K.cienie.brylaTelefonu(cien('texture(uShade, c)'), DZIURY, FINISH) : FRAG(), side: THREE.DoubleSide, defines, uniforms: { ...shared, ...K?.latarnie, ...(K && { uPlamy }), uHaze: haze, uBase: { value: 0 } } }); m.defaultAttributeValues = { ...m.defaultAttributeValues, aMove: [0, 0, -1, 0] }; return m;
}

/** Bufory mniejsze i o jeden wierzcholek dluzsze: sterowniki Xclipse zle czytaja sam koniec bufora (Mozilla, blad 1983036). */
export function pack(g) {
  if (g.userData.packed) return; g.userData.packed = true;
  for (const [k, a] of Object.entries(g.attributes)) { const type = k === 'aSkin' ? Uint8Array : a.array.constructor, to = new type(a.array.length + a.itemSize); to.set(a.array); g.setAttribute(k, new THREE.BufferAttribute(to, a.itemSize, a.normalized)); }
}

// ---- Otoczenie, zanim dojda zdjecia ------------------------------------------------------------------------------

const PLAIN = {
  sky: { vertexShader: 'varying vec3 vD; void main() { vD = position; vec4 p = projectionMatrix * vec4(mat3(viewMatrix) * position, 1.); gl_Position = p.xyww; }', fragmentShader: /* glsl */`
uniform vec3 uHaze, uSkyT, uSun, uSunC; uniform vec4 uEnv, uVeil; uniform int uPlace; varying vec3 vD;
void main() {
  vec3 d = normalize(vD), c; float up = max(d.y, 0.), s = max(dot(d, uSun), 0.);
  if (uPlace == 1) c = mix(uVeil.rgb, vec3(.10, .42, .44), pow(up, 2.)); else if (uPlace == 2) c = vec3(.002, .003, .006) + vec3(1., .97, .90) * pow(s, 900.) * 1.4;
  else c = mix(uHaze, uHaze * vec3(.20, .36, .66), pow(up, .55)) + uSunC * pow(s, 40.) * .05;
  gl_FragColor = vec4(c, 1.);
  ${FINISH}
}` },
  // Zdjecie nieba zamiast barw, a w nocy gwiazdy i ksiezyc.
  photo: { vertexShader: 'varying vec3 vD; void main() { vD = position; vec4 p = projectionMatrix * vec4(mat3(viewMatrix) * position, 1.); gl_Position = p.xyww; }', fragmentShader: /* glsl */`
uniform sampler2D uSkyA, uSkyB; uniform vec3 uHaze, uSkyT, uSun, uFlash; uniform vec4 uEnv; uniform float uStars; varying vec3 vD;
vec3 photo(vec3 d, float lod) { vec2 u = vec2(atan(d.z, d.x) * .159155 + uEnv.y, 1. - acos(clamp(d.y, -.06, 1.)) / 1.64061); vec3 c = mix(textureLod(uSkyA, u, lod).rgb, textureLod(uSkyB, u, lod).rgb, uEnv.x); return (exp2(c * 7.01123) - 1.) * .125 * uEnv.z * uSkyT; }
float hash(vec3 p) { p = fract(p * vec3(.1031, .1030, .0973)); p += dot(p, p.yxz + 33.33); return fract((p.x + p.y) * p.z); }
void main() {
  vec3 d = normalize(vD), c = photo(d, 0.);
  if (uStars > 0.) {
    vec3 q = d * 150., i = floor(q); float h = hash(i), k = max(h - .982, 0.) / .018, e = acos(min(dot(d, uSun), 1.)); vec3 o = vec3(hash(i + 7.), hash(i + 13.), hash(i + 29.)) - .5;
    c += uStars * vec3(.85, .92, 1.) * step(.982, h) * smoothstep(.20, .02, length(fract(q) - .5 - o * .6)) * (.10 + 1.8 * k * k * k * k) * smoothstep(0., .30, d.y) * smoothstep(.060, .016, dot(c, vec3(.33))) + uStars * (vec3(1.5, 1.4, 1.25) * smoothstep(.0118, .0108, e) + vec3(.035, .042, .055) * exp(-e * 9.));
  }
  vec3 h = mix(photo(normalize(vec3(d.x, .06 * length(d.xz), d.z)), 5.), uHaze, .6); c = mix(c, h, exp(-max(d.y, 0.) * 13.) * .82); c = mix(h, c, smoothstep(-.004, .004, d.y)); c += uFlash * .022 * exp(-max(d.y, 0.) * 2.2) + (hash(vec3(gl_FragCoord.xy, 3.)) - .5) * .004;
  gl_FragColor = vec4(max(c, 0.), 1.);
  ${FINISH}
}` },
  land: { vertexShader: 'uniform mat4 uInv; uniform float uUnit; varying vec3 vP, vN, vEye; void main() { vP = position; vN = normal; vEye = (uInv * vec4(cameraPosition, 1.)).xyz / uUnit; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }', fragmentShader: /* glsl */`
uniform vec4 uPit[4]; uniform float uDig, uUnit, uSmooth; uniform vec3 uSun, uSunC, uFill, uHaze; varying vec3 vP, vN, vEye;
void main() {
  vec3 D = vP * uUnit; if (uSmooth < .5) for (int i = 0; i < 4; i++) if (D.z > uDig && D.x > uPit[i].x && D.x < uPit[i].y && D.z < uPit[i].z && D.z > uPit[i].w) discard;
  float r = length(vP.xz), n = sin(vP.x * .031 + 2. * sin(vP.z * .017)) * sin(vP.z * .027 + 2. * sin(vP.x * .013)); vec3 N = normalize(vN), c = mix(vec3(.094, .118, .050), vec3(.060, .082, .036), smoothstep(90., 420., r)) * (1. + .16 * n);
  vec3 o = c * (uSunC * max(dot(N, uSun), 0.) * .3183 + uFill * (.80 + .20 * N.y)); gl_FragColor = vec4(mix(uHaze * .8, o, exp(-distance(vP, vEye) / 3800.)), 1.);
  ${FINISH}
}` },
  pit: { fragmentShader: /* glsl */`
uniform vec4 uPit[4]; uniform float uDig, uUnit, uDeep; uniform vec3 uSun, uSunC, uFill; varying vec3 vP, vN;
void main() {
  vec3 D = vP * uUnit, N = normalize(vN), O = D - N * 2.; if (N.y < .5) for (int i = 0; i < 4; i++) if (O.z > uDig + 1. && O.x > uPit[i].x && O.x < uPit[i].y && O.z < uPit[i].z - .5 && O.z > uPit[i].w) discard;
  float up = uDeep / uUnit; vec3 c = mix(vec3(.105, .068, .038), vec3(.30, .215, .125), smoothstep(-.25, -.62, vP.y)); gl_FragColor = vec4(c * (uSunC * max(dot(N, uSun), 0.) * .16 + uFill * (.40 + .55 * smoothstep(-up, 0., vP.y))), 1.);
  ${FINISH}
}` },
};
/** Prosty odpowiednik materialu swiata: te same liczby, zadnych obrazkow. */
export function plain(kind, full) {
  // Wykop kladzie wierzcholki tak samo, jak pelny material.
  const { vertexShader = full.vertexShader, fragmentShader } = K ? { ...PLAIN[kind], fragmentShader: (kind === 'photo' ? K.cienie.nieboTelefonu : K.cienie.prosto[kind])(FINISH) } : PLAIN[kind];
  return new Shader({ side: full.side, depthWrite: full.depthWrite, polygonOffset: full.polygonOffset, polygonOffsetFactor: full.polygonOffsetFactor, polygonOffsetUnits: full.polygonOffsetUnits, uniforms: full.uniforms, vertexShader, fragmentShader });
}

// ---- Faktury ---------------------------------------------------------------------------------------------------

const LAYERS = 14;
const array = (levels, n, o, layers = LAYERS) => Object.assign(new THREE.CompressedArrayTexture(levels, n, n, layers, THREE.RGBAFormat, THREE.UnsignedByteType), { wrapS: THREE.RepeatWrapping, wrapT: THREE.RepeatWrapping, magFilter: THREE.LinearFilter, needsUpdate: true, ...o });
/** Szara, gladka faktura, zanim wczyta sie prawdziwa. */
export const blank = () => array([{ data: new Uint8Array(4 * LAYERS).fill(128), width: 1, height: 1 }], 1, { minFilter: THREE.LinearFilter });
const picture = async file => { const i = new Image(); i.src = new URL(`./swiat/lekki/${file}`, import.meta.url).href; await i.decode().catch(() => { throw Object.assign(new Error(`obrazy: ${file}`), { net: true }); }); return i; };
/** Arkusz z `tools/swiat/faktury.py`: 14 wierszy, w kazdym cztery kanaly obok siebie w odcieniach szarosci. Zmniejszone kopie liczy procesor. */
export async function detail() {
  const i = await picture('faktury.webp'), n = i.width / 4, c = document.createElement('canvas'); c.width = i.width; c.height = n; const g = c.getContext('2d', { willReadFrequently: true }), size = 4 * n * n, base = new Uint8Array(LAYERS * size);
  for (let l = 0; l < LAYERS; l++) { g.drawImage(i, 0, -l * n); const d = g.getImageData(0, 0, 4 * n, n).data; for (let k = 0; k < 4; k++) for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) base[l * size + 4 * (y * n + x) + k] = d[4 * (y * 4 * n + k * n + x)]; if (l % 4 === 3) await new Promise(f => setTimeout(f)); }
  const levels = [{ data: base, width: n, height: n }];
  for (let m = n / 2; m >= 1; m /= 2) { const a = levels.at(-1).data, w = 2 * m, b = new Uint8Array(LAYERS * 4 * m * m); for (let l = 0; l < LAYERS; l++) for (let y = 0; y < m; y++) for (let x = 0; x < m; x++) for (let k = 0; k < 4; k++) { const p = 4 * (l * w * w + 2 * y * w + 2 * x) + k; b[4 * (l * m * m + y * m + x) + k] = (a[p] + a[p + 4] + a[p + 4 * w] + a[p + 4 * w + 4] + 2) >> 2; } levels.push({ data: b, width: m, height: m }); }
  return array(levels, n, { minFilter: THREE.LinearMipmapLinearFilter, anisotropy: 2 });
}

/** Low-poly nie ma faktur. Z tablicy zostaje sam szum pogody, bo czytaja go burza, morze i dno: jedna warstwa, a prosba o kazda inna trafia w nia. */
export function pogoda() { const t = noise(); for (const { data: d } of t.mipmaps) for (let i = 0; i < d.length; i += 4) d[i + 2] = d[i + 3]; return array(t.mipmaps, t.image.width, { minFilter: THREE.LinearMipmapLinearFilter }, 1); }

const uPlamy = { value: null };
/** Dwa szumy z siatki trojkatow w jednym obrazku (`kszum2` w `lowpoly/cienie.js`): karta telefonu czyta go raz, zamiast liczyc szesc liczb losowych w kazdym punkcie. */
export function plamy() {
  if (uPlamy.value) return uPlamy.value; const { k, n } = K.cienie.PLAMY, z = n / k, d = new Uint8Array(2 * n * n), w = new Float32Array(2 * k * k); let r = 20260729; for (let i = 0; i < w.length; i++) { r = (Math.imul(r, 1664525) + 1013904223) >>> 0; w[i] = 255 * r / 4294967296; }
  const at = (x, y, c) => w[2 * ((y % k) * k + x % k) + c];
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) { const i = Math.floor(x / z), j = Math.floor(y / z), f = x / z - i, g = y / z - j, a = Math.max(f, g), b = Math.min(f, g), e = f > g ? 1 : 0; for (let c = 0; c < 2; c++) d[2 * (y * n + x) + c] = at(i, j, c) * (1 - a) + at(i + e, j + 1 - e, c) * (a - b) + at(i + 1, j + 1, c) * b + .5; }
  const mipmaps = [{ data: d, width: n, height: n }]; for (let m = n / 2; m >= 1; m /= 2) { const a = mipmaps.at(-1).data, q = 2 * m, b = new Uint8Array(2 * m * m); for (let y = 0; y < m; y++) for (let x = 0; x < m; x++) for (let c = 0; c < 2; c++) { const p = 2 * (2 * y * q + 2 * x) + c; b[2 * (y * m + x) + c] = (a[p] + a[p + 2] + a[p + 2 * q] + a[p + 2 * q + 2] + 2) >> 2; } mipmaps.push({ data: b, width: m, height: m }); }
  return uPlamy.value = Object.assign(new THREE.DataTexture(d, n, n, THREE.RGFormat, THREE.UnsignedByteType), { mipmaps, wrapS: THREE.RepeatWrapping, wrapT: THREE.RepeatWrapping, magFilter: THREE.LinearFilter, minFilter: THREE.LinearMipmapNearestFilter, needsUpdate: true });
}

/** Szum dla wody, pary i dymu: ten sam, co w `fluid.js`, tylko liczony na procesorze. */
export function noise(n = 128) {
  const fract = v => v - Math.floor(v), hash = (x, y) => { let a = fract(x * 0.1031), b = fract(y * 0.1031), c = a; const q = a * (b + 33.33) + b * (c + 33.33) + c * (a + 33.33); a += q; b += q; c += q; return fract((a + b) * c); };
  const one = (u, v, a, b) => { const p = u * a, q = v * b, i = Math.floor(p), j = Math.floor(q); let f = p - i, g = q - j; f = f * f * (3 - 2 * f); g = g * g * (3 - 2 * g); const x = i % a, y = j % b, X = (i + 1) % a, Y = (j + 1) % b; return (hash(x, y) * (1 - f) + hash(X, y) * f) * (1 - g) + (hash(x, Y) * (1 - f) + hash(X, Y) * f) * g; };
  const fbm = (u, v, a, b) => { let s = 0, k = 0.5; for (let i = 0; i < 5; i++) { s += k * one(u, v, a, b); a *= 2; b *= 2; k *= 0.5; } return s / 0.97; }, d = new Uint8Array(4 * n * n), soft = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    const u = (x + 0.5) / n, v = (y + 0.5) / n, k = 4 * (y * n + x), i = Math.floor(u * 12), j = Math.floor(v * 12); let drop = 0;
    for (let b = -1; b < 2; b++) for (let a = -1; a < 2; a++) { const p = (i + a + 12) % 12, q = (j + b + 12) % 12; if (hash(p + 21, q + 21) < 0.35) continue; const r = 0.12 + 0.32 * hash(p + 9, q + 9), l = Math.hypot(i + a + hash(p, q) * 0.8 + 0.1 - u * 12, j + b + hash(p + 5, q + 5) * 0.8 + 0.1 - v * 12); drop = Math.max(drop, 1 - soft(r * 0.35, r, l)); }
    d[k] = 255 * fbm(u, v, 4, 4); d[k + 1] = 255 * fbm(u, v, 3, 18); d[k + 2] = 255 * drop; d[k + 3] = 255 * fbm(u + 0.3, v + 0.3, 20, 20);
  }
  const levels = [{ data: d, width: n, height: n }]; for (let m = n / 2; m >= 1; m /= 2) { const a = levels.at(-1).data, w = 2 * m, b = new Uint8Array(4 * m * m); for (let y = 0; y < m; y++) for (let x = 0; x < m; x++) for (let k = 0; k < 4; k++) { const p = 4 * (2 * y * w + 2 * x) + k; b[4 * (y * m + x) + k] = (a[p] + a[p + 4] + a[p + 4 * w] + a[p + 4 * w + 4] + 2) >> 2; } levels.push({ data: b, width: m, height: m }); }
  const t = new THREE.DataTexture(d, n, n, THREE.RGBAFormat); return Object.assign(t, { mipmaps: levels, generateMipmaps: false, wrapS: THREE.RepeatWrapping, wrapT: THREE.RepeatWrapping, minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter, needsUpdate: true });
}

// ---- Swiatlo ---------------------------------------------------------------------------------------------------

const AWAY = new THREE.Matrix4().set(0, 0, 0, 9, 0, 0, 0, 9, 0, 0, 0, 9, 0, 0, 0, 1);
/** Dopoki nie ma mapy cienia, shadery dostaja pusta, bo sterownik nie przyjmie braku tekstury. */
const empty = () => Object.assign(new THREE.DepthTexture(1, 1, THREE.UnsignedShortType), { compareFunction: THREE.LessEqualCompare, needsUpdate: true });
let worker = null, turn = 0;
/** To samo, co `Light`, tylko ze swiatlo rozproszone liczy procesor w osobnym watku, a mapa cienia rusza dopiero na swoim stopniu. */
export class Soft extends Light {
  constructor(renderer) { super(renderer); this.sun = false; this.none = shared.uShade.value = empty(); shared.uShadeM.value.copy(AWAY); }
  set(meshes, box, lamps, core, reach, z, draw) {
    this.dispose(); this.box = box; this.scene = new THREE.Scene(); this.meshes = meshes; this.todo = 0; const id = this.id = ++turn, send = [], give = [];
    for (const m of meshes) {
      const d = draw?.(m) ?? new THREE.Mesh(m.geometry); d.material = this.solidDepth; d.frustumCulled = false; if (!m.userData.bezCienia) this.scene.add(d); pack(m.geometry);
      const a = m.geometry.attributes, n = a.position.count, sky = new Uint8Array(4 * n), N = a.normal, up = N.array.BYTES_PER_ELEMENT === 1 ? 127 : N.array.BYTES_PER_ELEMENT === 2 ? 32767 : 1;
      // Zanim watek policzy swoje, strona zwrocona do nieba jest jasniejsza.
      for (let i = 0; i < n; i++) { const y = N.array[i * N.itemSize + 1] / up; sky[4 * i] = 92 + 28 * y; sky[4 * i + 1] = 99 + 30 * y; sky[4 * i + 2] = 112 + 36 * y; sky[4 * i + 3] = 255; }
      m.geometry.setAttribute('aBake', new THREE.BufferAttribute(sky, 4, true)); m.geometry.setAttribute('aLamp', new THREE.BufferAttribute(new Uint8Array(4 * n), 4, true));
      // Cien rzuca makieta z daleka, bez drobiazgow i bez kawalkow, ktore widac dopiero po wybuchu.
      const src = m.geometry.index.array, list = m.visible && !m.userData.bezCienia ? d.chunks?.list.filter(q => !q.hidden).map(q => [3 * (q.at + q.n[0]), 3 * (q.at + q.n[0] + q.n[1] + q.n[2])]) ?? [[0, src.length]] : [], index = new Uint32Array(list.reduce((s, [p, q]) => s + q - p, 0)); let at = 0; for (const [p, q] of list) { index.set(src.subarray(p, q), at); at += q - p; }
      const group = new Uint8Array(n); for (let i = 0; i < n; i++) group[i] = a.aSkin.array[4 * i + 3]; const p = a.position.array.slice(), v = N.array.slice(); send.push({ p, v, up, step: N.itemSize, group, index, lit: m.visible }); give.push(p.buffer, v.buffer, group.buffer, index.buffer);
    }
    try {
      if (!worker) { worker = new Worker(new URL('./bake.js', import.meta.url)); worker.onerror = e => { console.warn('swiatlo', e.message); worker = null; }; }
      worker.onmessage = e => { if (e.data.id === this.id) this._take(e.data); };
      worker.postMessage({ kind: 'set', id, meshes: send, box: [box.min.toArray(), box.max.toArray()], lamps, core, reach, dirs: this.dirs.map(d => d.toArray()), range: RANGE }, give);
    } catch (e) { console.warn('swiatlo', e); }
    this.cast(); this.start();
  }
  _take({ mesh, sky, lamp }) { const g = this.meshes[mesh].geometry; for (const [k, v] of [['aBake', sky], ['aLamp', lamp]]) if (v && g.attributes[k]) { g.attributes[k].array.set(v); g.attributes[k].needsUpdate = true; } }
  start() { worker?.postMessage({ kind: 'sky', id: this.id, cut: [...fate.uCut.value], open: this.open, sun: shared.uSun.value.toArray() }); }
  cast() { if (this.sun) { shared.uShade.value = this.shadow.depthTexture; super.cast(); } }
  /** Wlacza mape cienia. */
  shine(v) { this.sun = v; if (v) this.cast(); else { shared.uShade.value = this.none; shared.uShadeM.value.copy(AWAY); } }
  section() {}
  run() {}
  tick() {}
  dispose() { this.id = -1; }
}
