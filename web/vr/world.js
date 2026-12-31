// Swiat dookola elektrowni: niebo, teren po horyzont, las, rzeka, droga i linia wysokiego napiecia. Okret dostaje morze, a statek kosmos.
// Wszystko stoi w ukladzie makiety, w metrach, wiec obraca sie i rosnie razem z nia. Obrazki: zobacz `swiat/ZRODLA.txt`.
import * as THREE from 'three';
import { Shader, tier } from './tier.js';
import { shared, base, FINISH, LIGHT } from './look.js';
import { K, skad } from './styl.js';

const V = (...a) => new THREE.Vector3(...a), deg = Math.PI / 180, step = (a, b, v) => { const t = Math.min(1, Math.max(0, (v - a) / (b - a))); return t * t * (3 - 2 * t); };
const from = (az, el) => V(Math.cos(az * deg) * Math.cos(el * deg), Math.sin(el * deg), Math.sin(az * deg) * Math.cos(el * deg));
/** Pol boku mapy terenu w metrach i zasieg siatki terenu. */
const REACH = 3000, EDGE = 9000, SEA = -3.3;

/** Pory dnia: kierunek slonca albo ksiezyca, jego swiatlo, swiatlo nieba, barwa nieba i mgly, lampy i jasnosc obrazu. */
const TIMES = {
  day: { sun: from(128.9, 46), light: [4.5, 4.2, 3.7], fill: [0.40, 0.46, 0.63], amb: [1, 1, 1], mix: 0, gain: 1, tint: [1, 1, 1], ground: [0.17, 0.165, 0.11], haze: [0.66, 0.82, 1.04], lamps: 0.5, stars: 0, posts: 0, show: 0.86 },
  dusk: { sun: from(140, 9), light: [3.6, 1.95, 0.88], fill: [0.27, 0.27, 0.35], amb: [0.66, 0.58, 0.56], mix: 1, gain: 0.72, tint: [1.05, 0.98, 0.98], ground: [0.075, 0.062, 0.042], haze: [1.00, 0.74, 0.60], lamps: 0.95, stars: 0, posts: 0.7, show: 1.0 },
  night: { sun: from(128.9, 46), light: [0.42, 0.54, 0.80], fill: [0.062, 0.088, 0.150], amb: [0.16, 0.19, 0.24], mix: 0, gain: 0.085, tint: [0.55, 0.80, 1.30], ground: [0.018, 0.021, 0.023], haze: [0.026, 0.041, 0.074], lamps: 1, stars: 1, posts: 1, show: 1.35 },
  // Pod woda swiatlo idzie z gory, zielonkawe i rozproszone, a w kosmosie jest tylko slonce i odblask planety.
  sea: { sun: from(118, 66), light: [1.35, 2.7, 2.7], fill: [0.10, 0.29, 0.33], amb: [0.26, 0.66, 0.58], mix: 0, gain: 1, tint: [1, 1, 1], ground: [0.01, 0.04, 0.05], lamps: 1, stars: 0, posts: 0, show: 1.15 },
  space: { sun: from(140, 28), light: [6.2, 6.0, 5.7], fill: [0.035, 0.045, 0.065], amb: [0.07, 0.085, 0.11], mix: 0, gain: 1, tint: [1, 1, 1], ground: [0.10, 0.16, 0.26], lamps: 1, stars: 1, posts: 0, show: 0.95 },
};
const FILES = ['niebo-dzien', 'niebo-zmierzch', 'mapa', 'mapa-d', 'trawa', 'laka', 'gleba', 'drzewa', 'drzewa-n', 'beton', 'blacha', 'stal', 'asfalt', 'grunt', 'papa', 'posadzka', 'zwir'];
/** Obrazki, ktore maja mala wersje (`tools/swiat/lekkie.py`), i te, ktore daje sie jeszcze zmniejszyc: drzewa zgubilyby przy tym barwe brzegow. */
const SMALL = new Set(['niebo-dzien', 'niebo-zmierzch', 'mapa', 'trawa', 'laka', 'drzewa', 'drzewa-n', 'beton', 'blacha', 'asfalt', 'grunt', 'zwir']), HALF = new Set(['niebo-dzien', 'niebo-zmierzch', 'mapa', 'trawa', 'laka', 'gleba']);
/** Drzewa z arkusza: szerokosc do wysokosci obrazka, wysokosc drzewa w metrach i poprawka barwy. */
const TREES = [[0.372, 21, [1.25, 1.42, 1.25]], [0.464, 16, [1.25, 1.42, 1.25]], [0.436, 21, [0.62, 0.90, 0.62]], [0.482, 18, [0.62, 0.90, 0.62]], [1.018, 17, [0.62, 0.74, 0.56]], [0.963, 14, [0.66, 0.64, 0.52]], [0.980, 14, [0.60, 0.72, 0.60]], [0.866, 3.2, [0.56, 0.70, 0.48]]];

export const files = {};
/** Wczytuje obrazki strony i zwraca arkusze faktur dla `makeDetail`. */
export async function load(renderer, tick) {
  const l = new THREE.TextureLoader(); l.setPath(skad('./swiat/', import.meta.url).href); let n = 0;
  // Telefon pobiera male wersje obrazkow, a na najlzejszym poziomie jeszcze je zmniejsza.
  await Promise.all(FILES.map(async f => {
    const small = tier.light && SMALL.has(f), t = files[f] = await l.loadAsync(`${small ? 'lekki/' : ''}${f}.webp`); tick?.(++n / FILES.length);
    if (tier.half && HALF.has(f)) { const i = t.image, c = document.createElement('canvas'); c.width = i.width / 2; c.height = i.height / 2; const g = c.getContext('2d', { willReadFrequently: true }); g.imageSmoothingQuality = 'high'; g.drawImage(i, 0, 0, c.width, c.height); t.image = c; }
  }));
  trim(renderer); return sheets();
}
/** Jak karta ma czytac kazdy obrazek. */
function trim(renderer) {
  // Filtr ukosny na calym terenie kosztuje na slabej karcie wiecej niz reszta sceny razem.
  const many = Math.min(2, renderer.capabilities.getMaxAnisotropy());
  for (const f of ['mapa', 'trawa', 'laka', 'gleba', 'drzewa']) files[f].colorSpace = THREE.SRGBColorSpace;
  for (const f of ['trawa', 'laka', 'gleba']) Object.assign(files[f], { wrapS: THREE.RepeatWrapping, wrapT: THREE.RepeatWrapping, anisotropy: many });
  Object.assign(files.mapa, { wrapS: THREE.MirroredRepeatWrapping, wrapT: THREE.MirroredRepeatWrapping, anisotropy: many });
  for (const f of ['niebo-dzien', 'niebo-zmierzch']) files[f].wrapS = THREE.RepeatWrapping;
  for (const f of ['beton', 'blacha', 'stal', 'asfalt', 'grunt', 'papa', 'posadzka', 'zwir']) files[f].generateMipmaps = false, files[f].minFilter = THREE.LinearFilter;
}
/** Telefon: na poczatku obrazki sa puste, tylko mape wysokosci od razu czyta procesor. */
export async function hollow(renderer) { for (const f of FILES) files[f] = new THREE.Texture(); await fill(['mapa-d'], false); trim(renderer); }
/** Wczytuje obrazki `list` do ich pustych miejsc; na karte ida przy pierwszym rysowaniu. */
export const fill = (list, use = true) => Promise.all(list.map(async f => {
  const i = new Image(); i.src = skad(`./swiat/${SMALL.has(f) ? 'lekki/' : ''}${f}.webp`, import.meta.url).href; await i.decode().catch(() => { throw Object.assign(new Error(`obrazy: ${f}`), { net: true }); }); files[f].image = i; if (use) files[f].needsUpdate = true;
}));
export const sheets = () => ({ 1: files.beton, 2: files.blacha, 3: files.stal, 5: files.asfalt, 6: files.grunt, 8: files.papa, 10: files.posadzka, 12: files.zwir });

// ---- Uksztaltowanie terenu --------------------------------------------------------------------------------------

/** Srodek miasta za rzeka (`town.js`) w metrach od elektrowni: stoi na stoku, zwrocone do niej. */
export const TOWN = [200, -1230];
/** Os drogi publicznej i rzeki; tak samo licza je `tools/swiat/mapa.py` i shader terenu. */
const roadZ = x => 96 + step(170, 900, Math.abs(x)) * (110 * Math.sin(x / 720) + 40 * Math.sin(x / 310));
class Ground {
  constructor() {
    const i = files['mapa-d'].image, c = document.createElement('canvas'); c.width = this.n = i.width; c.height = i.height; const g = c.getContext('2d', { willReadFrequently: true }); g.drawImage(i, 0, 0); this.d = g.getImageData(0, 0, c.width, c.height).data; this.knoll = null;
  }
  /** Jaka czesc drzew rosnie w tym miejscu: miasto stoi na polanie, a las przed nim jest przerzedzony i widac je z elektrowni. */
  wild(x, z) { if (Math.hypot((x - TOWN[0]) / 640, (z - TOWN[1]) / 400) < 1) return 0.05; return z < -150 && z > TOWN[1] && Math.abs(x - TOWN[0] * z / TOWN[1]) < 70 + 0.5 * -z ? 0.10 : 1; }
  /** Kanal `k` mapy w punkcie: 0 wysokosc, 1 las, 2 woda. Poza mapa teren odbija sie jak w lustrze. */
  read(x, z, k) {
    const n = this.n, fold = v => { let t = (v / REACH + 1) / 2; t = Math.abs(((t % 2) + 2) % 2); return (t > 1 ? 2 - t : t) * n - 0.5; }, u = fold(x), v = fold(z), i = Math.floor(u), j = Math.floor(v), p = (a, b) => this.d[4 * (Math.min(n - 1, Math.max(0, b)) * n + Math.min(n - 1, Math.max(0, a))) + k];
    const a = u - i, b = v - j; return ((p(i, j) * (1 - a) + p(i + 1, j) * a) * (1 - b) + (p(i, j + 1) * (1 - a) + p(i + 1, j + 1) * a) * b) / 255;
  }
  height(x, z) {
    const r = Math.hypot(x, z); let h = 0;
    if (r > 150) { const e = 7; h = (this.read(x, z, 0) * 2 + this.read(x + e, z, 0) + this.read(x - e, z, 0) + this.read(x, z + e, 0) + this.read(x, z - e, 0)) / 6 * 100 - 10; h *= step(150, 240, r); h += step(3000, 6500, r) * 70 * (0.6 + 0.4 * Math.sin(x / 900) * Math.cos(z / 1300)); }
    h += 20 * step(1.25, 0.35, Math.hypot((x - TOWN[0]) / 760, (z - TOWN[1]) / 520)); const k = this.knoll; if (k) h += k.h * (1 - step(k.top, k.top + k.h * 3.1, Math.hypot(x - k.x, (z - k.z) * 1.15)));
    return h;
  }
}

/** Wspolne dla shaderow swiata: miejsce w metrach, oko w metrach, cien, mgla przy horyzoncie. */
export const HEAD = /* glsl */`
precision highp sampler2DArray; uniform sampler2DArray uDetail; uniform float uUnit, uNight; uniform vec4 uFire, uPostA; uniform highp sampler2D uPosts; uniform vec3 uFireC; uniform vec3 uFlash;
${LIGHT}
uniform vec3 uHaze; uniform float uThick;
// Barwa powietrza tuz nad horyzontem w te strone.
vec3 brim(vec3 to) { return mix(heaven(normalize(vec3(to.x, .06 * length(to.xz), to.z)), 5.5), uHaze, .6); }
vec3 mist(vec3 c, vec3 to, float d) {
  float f = exp(-d / uThick); if (f > .995) return c;
  return mix(brim(to), c, f);
}
vec3 local(vec3 P, vec3 N) {
  vec3 o = vec3(0.);
  if (uNight > 0.) { vec2 q = (P.xz - uPostA.xy) * uPostA.zw; if (max(abs(q.x - .5), abs(q.y - .5)) < .5) { vec2 l = textureLod(uPosts, q, 0.).rg; o += vec3(2.1, 1.42, .80) * uNight * mix(l.g, l.r, clamp(N.y, 0., 1.)) * clamp(1.8 - P.y * .1, 0., 1.); } }
  if (uFire.w > 0.) { vec3 d = uFire.xyz / uUnit - P; float r = length(d) + .01, w = uFire.w / uUnit * 1.6, k = max(1. - r / w, 0.); o += uFireC * k * k * (.35 + .65 * max(dot(N, d / r), 0.)); }
  if (uFlash.r > .002) { vec3 d = uFire.xyz / uUnit - P; o += uFlash * (.4 + .6 * max(N.y, 0.)) / (1. + dot(d, d) / 7000.); } return o;
}`;
export const own = o => ({ uDetail: shared.uDetail, uUnit: shared.uUnit, uFire: shared.uFire, uFireC: shared.uFireC, uFlash: shared.uFlash, uNight: posts.night, uPosts: posts.map, uPostA: posts.at, uHaze: posts.haze, uThick: posts.thick, uSun: shared.uSun, uSunC: shared.uSunC, uFill: shared.uFill, uShade: shared.uShade, uShadeM: shared.uShadeM, uTexel: shared.uTexel, uSkyA: shared.uSkyA, uSkyB: shared.uSkyB, uEnv: shared.uEnv, uSkyT: shared.uSkyT, uGround: shared.uGround, uVeil: shared.uVeil, uInv: shared.uInv, ...K?.uniforms, ...o });
const posts = { night: { value: 0 }, haze: { value: new THREE.Color(0, 0, 0) }, thick: { value: 3800 }, at: { value: new THREE.Vector4(0, 0, 0, 0) }, map: { value: null } };
if (K) { K.pory(TIMES); Object.assign(K.latarnie, { uNight: posts.night, uPosts: posts.map, uPostA: posts.at }); }
/** Swiatlo latarni policzone raz na mapie placu: czerwony kanal to grunt, zielony to rzeczy, ktore stoja (drzewa, plot). */
function lampMap(list) {
  const old = posts.map.value; posts.at.value.set(1e6, 1e6, 0, 0); const n = 192, d = new Uint16Array(4 * n * n), H = THREE.DataUtils.toHalfFloat;
  if (list.length) {
    const x0 = Math.min(...list.map(l => l[0] - l[3])), x1 = Math.max(...list.map(l => l[0] + l[3])), z0 = Math.min(...list.map(l => l[2] - l[3])), z1 = Math.max(...list.map(l => l[2] + l[3])); posts.at.value.set(x0, z0, 1 / (x1 - x0), 1 / (z1 - z0));
    for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) { const x = x0 + (x1 - x0) * (i + 0.5) / n, z = z0 + (z1 - z0) * (j + 0.5) / n; let up = 0, side = 0; for (const [a, y, b, w] of list) { const f = (x - a) ** 2 + (z - b) ** 2; for (const h of [0, 3]) { const r = f + (y - h) ** 2, k = Math.max(1 - r / (w * w), 0), e = k * k * 9 / (r * 0.12 + 6); if (h) side += e * 0.4; else up += e * y / Math.sqrt(r + 0.01); } } d[4 * (j * n + i)] = H(up); d[4 * (j * n + i) + 1] = H(side); }
  }
  const t = posts.map.value = new THREE.DataTexture(d, n, n, THREE.RGBAFormat, THREE.HalfFloatType); t.minFilter = t.magFilter = THREE.LinearFilter; t.needsUpdate = true; old?.dispose();
}
export const EYE = 'uniform mat4 uInv; uniform float uUnit; varying vec3 vP, vEye;\nvec3 eye() { return (uInv * vec4(cameraPosition, 1.)).xyz / uUnit; }';

// ---- Niebo ------------------------------------------------------------------------------------------------------

const skyMaterial = () => new Shader({ side: THREE.DoubleSide, depthWrite: false, uniforms: own({ uStars: { value: 0 }, uPlace: { value: 0 }, uTime: shared.uTime }), vertexShader: /* glsl */`
varying vec3 vD; void main() { vD = position; vec4 p = projectionMatrix * vec4(mat3(viewMatrix) * position, 1.); gl_Position = p.xyww; }`, fragmentShader: (K ? K.cienie.niebo : f => f)(/* glsl */`
${HEAD}
uniform float uStars, uTime; uniform int uPlace; varying vec3 vD;
float hash(vec3 p) { p = fract(p * vec3(.1031, .1030, .0973)); p += dot(p, p.yxz + 33.33); return fract((p.x + p.y) * p.z); }
vec3 stars(vec3 d, float n, float rare) {
  vec3 q = d * n, i = floor(q), f = fract(q) - .5; float h = hash(i); if (h < rare) return vec3(0.);
  vec3 o = vec3(hash(i + 7.), hash(i + 13.), hash(i + 29.)) - .5; float k = (h - rare) / (1. - rare), r = length(f - o * .6);
  return mix(vec3(1., .80, .62), vec3(.72, .84, 1.), hash(i + 41.)) * smoothstep(.16, .02, r) * (.10 + 2.2 * k * k * k * k * k * k);
}
float cloud(vec3 d, float s, float layer) { vec3 w = abs(d); w = w * w * w; w /= w.x + w.y + w.z; vec2 a = d.yz * s, b = d.xz * s, c = d.xy * s; return texture(uDetail, vec3(a, layer)).b * w.x + texture(uDetail, vec3(b + .3, layer)).b * w.y + texture(uDetail, vec3(c + .6, layer)).b * w.z; }
float fine(vec3 d, float s) { return cloud(d, s, 13.) * .52 + cloud(d.zxy, s * 2.1, 13.) * .27 + cloud(d.yzx, s * 4.3, 13.) * .14 + cloud(d, s * 8.7, 13.) * .07; }
void main() {
  vec3 d = normalize(vD), c;
  if (uPlace == 1) {
    // Pod woda: jasno od gory, ciemno w glebi, a od slonca ida smugi swiatla.
    float up = d.y * .5 + .5; c = mix(vec3(.0018, .010, .017), vec3(.012, .075, .095), smoothstep(.05, .62, up)); c = mix(c, vec3(.10, .42, .44), pow(smoothstep(.55, 1., up), 1.7));
    float s = max(dot(d, uSun), 0.); vec3 a = normalize(cross(uSun, vec3(0., 0., 1.))), b = cross(uSun, a); float t = atan(dot(d, a), dot(d, b));
    float ray = texture(uDetail, vec3(t * .8 + uTime * .004, .3 + uTime * .006, 13.)).g * texture(uDetail, vec3(t * 1.7 - uTime * .005, .7, 13.)).r; c += vec3(.10, .34, .33) * (pow(s, 5.) * .30 + pow(s, 2.2) * smoothstep(.16, .42, ray) * .42); c = mix(uVeil.rgb, c, smoothstep(.02, .42, d.y));
  } else {
    c = uPlace == 2 ? vec3(0.) : heaven(d, 0.);
    if (uStars > 0.) {
      vec3 g = normalize(vec3(.42, .56, -.71)); float band = exp(-pow(dot(d, g) * 3.4, 2.)), dust = fine(d, .55);
      vec3 s = stars(d, 170., .982) + stars(d.zxy, 90., .986) * 1.6 + stars(d.yzx, 260., 1. - .05 * band - .004) * .55; s += vec3(.045, .042, .052) * band * smoothstep(.38, .70, dust) * (uPlace == 2 ? 1. : .5);
      if (uPlace == 0) { float haze = smoothstep(.0, .30, d.y), clear = smoothstep(.060, .016, dot(c, vec3(.33))); s *= haze * clear * .9; }
      c += s * uStars;
      if (uPlace == 0) { float m = dot(d, uSun), e = acos(min(m, 1.)); c += vec3(1.7, 1.6, 1.4) * smoothstep(.0118, .0108, e) * (.62 + .5 * texture(uDetail, vec3((d.xy + d.z) * 26., 13.)).r) + vec3(.035, .042, .055) * exp(-e * 9.); }
    }
    if (uPlace == 2) {
      float m = max(dot(d, uSun), 0.); vec3 sun = vec3(1., .97, .90) * (smoothstep(.99990, .99996, m) * 60. + pow(m, 900.) * 1.4 + pow(m, 60.) * .035);
      // Planeta: kula daleko pod statkiem. Lady, morza i chmury sa z szumu, a brzeg swieci atmosfera.
      vec3 at = vec3(.10, -1.02, -.92); float R = 1.02, b = dot(d, at), q = dot(at, at) - b * b;
      if (b > 0. && q < R * R) {
        vec3 n = (d * (b - sqrt(R * R - q)) - at) / R; float land = fine(n + .13, .34), cl = fine(n * vec3(1., 1.7, 1.) + vec3(uTime * .0006, .2, .0), .62), cl2 = fine(n + .4, 1.9), cl3 = fine(n.zxy + cl * .10, 7.5), lit = max(dot(n, uSun), 0.), l = smoothstep(.505, .535, land);
        vec3 soil = mix(vec3(.050, .075, .030), vec3(.20, .15, .085), smoothstep(.45, .62, fine(n + .7, .9))), sea = vec3(.008, .028, .070); float w = smoothstep(.52, .66, cl * .56 + cl2 * .27 + cl3 * .17 + .004) * (.55 + .75 * smoothstep(.35, .62, cl3));
        vec3 h = normalize(uSun - d); float gl = pow(max(dot(n, h), 0.), 90.) * (1. - l) * (1. - w); vec3 s = mix(mix(sea, soil, l), vec3(.78), w * .94); float air = pow(1. - max(dot(n, -d), 0.), 2.6);
        s *= .80 + .5 * cl3; s = s * (lit * 1.25 + .004) + vec3(1.2, 1.05, .8) * gl * lit; c = mix(s, vec3(.20, .42, .92) * (lit * 1.2 + .01), .10 + .78 * air); sun = vec3(0.);
      } else { float e = sqrt(max(q, 0.)) - R; if (b > 0.) c += vec3(.16, .36, .95) * exp(-e * 46.) * 1.0 * smoothstep(-.35, .55, dot(normalize(d * b - at), uSun)); }
      c += sun;
    } else { vec3 h = brim(d); c = mix(c, h, exp(-max(d.y, 0.) * 13.) * .82); c = mix(h, c, smoothstep(-.004, .004, d.y)); }
  }
  if (uPlace == 0) c += uFlash * .022 * exp(-max(d.y, 0.) * 2.2);
  // Drobny szum, zeby plynne przejscia barw nie robily pasow.
  c += (hash(vec3(gl_FragCoord.xy, 3.)) - .5) * (.0035 + c * .012);
  gl_FragColor = vec4(max(c, 0.), 1.);
  ${FINISH}
}`) });

// ---- Teren ------------------------------------------------------------------------------------------------------

const landMaterial = u => new Shader({ polygonOffset: true, polygonOffsetFactor: 1, polygonOffsetUnits: 2, uniforms: own({ uMap: { value: files.mapa }, uGrass: { value: files.trawa }, uMeadow: { value: files.laka }, uFine: { value: Math.log2(shared.uDetail.value?.image?.width ?? 1024) }, ...u }), vertexShader: /* glsl */`
${EYE} varying vec3 vN; void main() { vP = position; vN = normal; vEye = eye(); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }`, fragmentShader: K ? K.cienie.ziemia(HEAD, FINISH, REACH) : /* glsl */`
${HEAD}
uniform sampler2D uMap, uGrass, uMeadow, uPlan; uniform vec4 uPit[4]; uniform float uDig, uSize, uSmooth, uFine, uSheet; uniform vec4 uScorch; varying vec3 vP, vN, vEye;
float roadZ(float x) { float a = abs(x), k = smoothstep(170., 900., a); return 96. + k * (110. * sin(x / 720.) + 40. * sin(x / 310.)); }
void main() {
  vec3 D = vP * uUnit; if (uSmooth < .5) for (int i = 0; i < 4; i++) if (D.z > uDig && D.x > uPit[i].x && D.x < uPit[i].y && D.z < uPit[i].z && D.z > uPit[i].w) discard;
  vec3 V = vEye - vP; float d = length(V); vec2 q = vP.xz; vec3 N = normalize(vN);
  vec3 map = texture(uMap, vec2(.5) + vec2(q.x, -q.y) / ${(2 * REACH).toFixed(1)}).rgb;
  float far = length(q), in_ = smoothstep(330., 190., far), close = exp(-d / 220.); // Wielkosc piksela na ziemi policzona raz: zdjecia czyta sie bez drogiego filtra ukosnego i tylko tam, gdzie je widac.
  float px = length(dFdx(q)), py = length(dFdy(q)), lod = log2(mix(min(px, py), max(px, py), .42) + 1e-6) + uFine; vec4 n = textureLod(uDetail, vec3(q / 61., 13.), lod - 5.93), m = n.gbra;
  // Trawa z bliska: dwa zdjecia w roznej skali, zeby nie bylo widac powtorzen. Dalej zostaje barwa z mapy.
  vec3 g = vec3(1.), w = textureLod(uGrass, q.yx / 27., lod - 4.75).rgb * vec3(8.6, 7.6, 25.);
  if (close > .10) {
    m = textureLod(uDetail, vec3(q.yx / 13.7, 13.), lod - 3.78); vec2 t = vec2(q.x * .80 + q.y * .60, q.y * .80 - q.x * .60) / 2.9, k = vec2(.42, .60); float e = smoothstep(k.x, k.y, n.r); vec3 a = vec3(0.), b = a;
    if (e < 1.) a = textureLod(uGrass, q / 2.1, lod - 1.07).rgb;
    if (e > 0.) b = textureLod(uMeadow, t, lod - 1.54).rgb;
    g = mix(a * vec3(8.6, 7.6, 25.), b * vec3(6.9, 6.4, 20.), e); g = mix(vec3(1.), mix(vec3(dot(g, vec3(.33))), g, .55), smoothstep(.10, .22, close));
  } vec3 lawn = vec3(.094, .118, .050) * mix(vec3(1.), vec3(1.34, 1.08, .95), smoothstep(.45, .72, n.b)) * (.70 + .62 * n.r);
  vec3 col = mix(map, lawn, in_ * .72) * mix(vec3(1.), g, .35 + .6 * close) * mix(vec3(1.), w, .45);
  float rough = 1., wet = 0., shut = 1.;
  // Droga publiczna: asfalt, linie, pobocze.
  float rz = q.y - roadZ(q.x), ar = abs(rz), fw = fwidth(rz) + .02; vec2 s = q / uSize + .5; vec3 p = vec3(0.); bool plan = uSmooth < .5 && s.x > 0. && s.x < 1. && s.y > 0. && s.y < 1.;
  if (plan) p = textureLod(uPlan, s, log2(mix(min(px, py), max(px, py), .25) / uSize) + uSheet).rgb; vec3 asphalt = vec3(.098, .098, .096); if (ar < 6. || p.r > .2) asphalt *= (.45 + 1.1 * textureLod(uDetail, vec3(q / 5.2, 5.), lod - 2.38).r) * (.80 + .4 * n.b);
  col = mix(col, vec3(.21, .19, .145) * (.5 + m.a), smoothstep(5.1 + m.r, 4.2, ar) * .85); float on = smoothstep(3.5 + fw, 3.5 - fw, ar + (m.a - .5) * .12);
  float mark = max(smoothstep(.09 + fw, .09, abs(ar - 3.18)), smoothstep(.08 + fw, .08, ar) * step(fract(q.x / 9.), .38)) * (.55 + .5 * m.b); col = mix(col, mix(asphalt, vec3(.50), mark * .8), on);
  // Plan zakladu: r asfalt, g beton, obie razem to biala farba, b brud i cien przy scianach.
  if (plan && max(p.r, max(p.g, p.b)) > .01) {
    float e = (m.a - .5) * .16, line = min(p.r, p.g); vec4 f = textureLod(uDetail, vec3(q / 4.6, 10.), lod - 2.20); vec2 j = abs(fract(q / 3.) - .5) * 3.; float gap = smoothstep(1.5 - .035 - fw * .5, 1.5, max(j.x, j.y));
    col = mix(col, vec3(.20, .18, .14) * (.6 + .8 * m.b), smoothstep(.02, .45, max(p.r, p.g)) * .7); col = mix(col, asphalt, smoothstep(.42, .58, p.r + e));
    col = mix(col, vec3(.30, .29, .265) * (.5 + f.r) * (.72 + .5 * n.b) * (1. - .45 * gap), smoothstep(.42, .58, p.g + e) * (1. - smoothstep(.45, .62, p.r))); col = mix(col, vec3(.56, .55, .51) * (.5 + .8 * m.b), smoothstep(.55, .85, line) * .85); shut = 1. - .62 * p.b; col *= 1. - .25 * p.b;
  }
  if (uScorch.w > 0.) { float r = length(q - uScorch.xy) + (n.r - .5) * 14.; col *= mix(1., .16 + .2 * m.r, uScorch.w * smoothstep(uScorch.z, uScorch.z * .35, r)); }
  float lit = max(dot(N, uSun), 0.) * shade(D, N * .5);
  vec3 o = col * (uSunC * lit * .3183 + uFill * (.80 + .20 * N.y) * shut + local(vP, N) * .5); gl_FragColor = vec4(mist(o, -V, d), 1.);
  ${FINISH}
}` });

/** Wykop pod przecietym budynkiem: plyta fundamentowa, chudy beton i warstwy gruntu na czole ciecia. */
const pitMaterial = u => new Shader({ side: THREE.DoubleSide, uniforms: own({ ...u, uCut: shared.uCut }), vertexShader: /* glsl */`
${EYE} uniform float uDig; uniform vec4 uPit[4]; attribute vec2 aSide; varying vec3 vN; varying float vI;
void main() { vec3 P = position; int i = int(aSide.y + .5); float back = max(uDig, uPit[i].w); P.z = P.z > .5 ? uPit[i].z : min(back, uPit[i].z); vN = normal; vI = aSide.x; vP = P / uUnit; vP.y = position.y / uUnit; vEye = eye(); gl_Position = uDig > uPit[i].z ? vec4(2., 2., 2., 1.) : projectionMatrix * modelViewMatrix * vec4(vP, 1.); }`, fragmentShader: K ? K.cienie.wykop(HEAD, FINISH) : /* glsl */`
${HEAD}
uniform vec4 uPit[4]; uniform float uDig, uDeep; varying vec3 vP, vN, vEye; varying float vI;
void main() {
  vec3 D = vP * uUnit, N = normalize(vN), O = D - N * 2.; int me = int(vI + .5);
  if (N.y < .5) for (int i = 0; i < 4; i++) if (O.z > uDig + 1. && O.x > uPit[i].x && O.x < uPit[i].y && O.z < uPit[i].z - .5 && O.z > uPit[i].w) discard;
  float x = abs(N.x) > .5 ? vP.z : vP.x, y = vP.y, up = uDeep / uUnit; vec4 e = texture(uDetail, vec3(x / 6.3, y / 6.3 + .37, 6.)), b = texture(uDetail, vec3(x / 3.1, y / 3.1, 1.)), s = texture(uDetail, vec3(x / 1.9, y / 1.9, 12.)), n = texture(uDetail, vec3(x / 23., y / 9., 13.));
  float wave = (n.r - .5) * .55; vec3 col = mix(vec3(.105, .068, .038), vec3(.30, .215, .125), smoothstep(-.25, -.62, y + wave * .4)); col = mix(col, vec3(.34, .30, .225) * (.7 + .5 * s.r), smoothstep(-2.1, -2.35, y + wave)); col *= .35 + 1.3 * e.r;
  if (N.y > .5) col = vec3(.25, .20, .14) * (.35 + 1.1 * texture(uDetail, vec3(vP.xz / 5., 6.)).r) * (.7 + .5 * texture(uDetail, vec3(vP.xz / 17., 13.)).r);
  // Fundament widac tylko na czole ciecia: plyta pod cala podloga, a pod nia pale.
  if (N.z > .5 && abs(D.z - uDig) < 2.) {
    float in_ = 0.; for (int i = 0; i < 4; i++) in_ = max(in_, step(uPit[i].x + .4 * uUnit, D.x) * step(D.x, uPit[i].y - .4 * uUnit) * step(uPit[i].w, uDig));
    float slab = step(-1.15, y) * in_, lean = step(-1.32, y) * in_, w = abs(fract(vP.x / 3.6) - .5) * 3.6, pile = step(w, .32) * step(y, -1.3) * in_; vec3 cut = vec3(.44, .425, .40) * (.72 + .32 * b.r + .22 * s.r);
    vec2 r = vec2(fract(vP.x / .6) - .5, 0.) * .6; float bar = smoothstep(.055, .035, length(vec2(r.x, y + .16))) + smoothstep(.055, .035, length(vec2(r.x, y + .98))); col = mix(col, vec3(.55, .53, .49), lean); col = mix(col, cut, max(slab, pile)); col = mix(col, vec3(.16, .085, .05), clamp(bar, 0., 1.) * slab);
  }
  float deep = smoothstep(-up, 0., y), lit = max(dot(N, uSun), 0.) * shade(D, N); vec3 V = vEye - vP;
  gl_FragColor = vec4(col * (uSunC * lit * .3183 + uFill * (.40 + .55 * deep) + local(vP, N) * .4), 1.);
  ${FINISH}
}` });

// ---- Las --------------------------------------------------------------------------------------------------------

const WOOD = /* glsl */`
attribute vec4 aTree, aKind; uniform vec4 uShape[8]; uniform vec3 uTint[8]; varying vec2 vUv; varying vec3 vTint, vR, vU, vF; varying float vH, vIn;
// Obrazek staje przodem do \`F\`; wiersz arkusza to wysokosc, z ktorej widac drzewo.
vec3 grow(vec3 F, out float row) {
  int k = int(aKind.x + .5); float h = aTree.w, e = asin(clamp(F.y, -1., 1.)) * 57.3 + aKind.w * 5.; row = e < 12. ? 0. : e < 33. ? 1. : e < 60. ? 2. : 3.;
  vec3 R = normalize(cross(vec3(0., 1., 0.), F)), U = cross(F, R); vec2 q = position.xy; float side = aKind.y > .5 ? 1. : -1.;
  vUv = vec2((float(k) + .5 + q.x * side * .995) / 8., 1. - (row + .5 - q.y * .995) / 4.); vR = R * side; vU = U; vF = F; vTint = uTint[k] * (.80 + .42 * fract(aKind.w * 7.3 + .5)) * mix(vec3(1.), vec3(1.12, 1.02, .82), fract(aKind.w * 3.1 + .7)); vH = q.y + .5; vIn = aKind.z;
  return aTree.xyz + vec3(0., h * .5 - h * .035, 0.) + R * q.x * h * uShape[k].x * 1.05 + U * q.y * h * 1.05;
}`;
const woodMaterial = shapes => new Shader({ side: THREE.DoubleSide, alphaToCoverage: true, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.ZeroFactor, blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor, uniforms: own({ uTrees: { value: files.drzewa }, uTreesN: { value: files['drzewa-n'] }, uCount: { value: 0 }, ...shapes }), vertexShader: K ? K.cienie.drzewo(EYE) : /* glsl */`
${EYE} ${WOOD}
// Cien drzewa rzuca jego plaski obrazek, wiec korona pyta o cien tuz przed nim, a nie w srodku: inaczej dzielilaby ja prosta kreska.
uniform vec3 uSun; varying vec3 vC; void main() { vEye = eye(); vec3 c = aTree.xyz + vec3(0., aTree.w * .5, 0.), F = normalize(vEye - c); float row; vP = grow(F, row); vC = c + uSun * aTree.w * .5; gl_Position = projectionMatrix * modelViewMatrix * vec4(vP, 1.); }`, fragmentShader: K ? K.cienie.las(HEAD, FINISH) : /* glsl */`
${HEAD}
uniform sampler2D uTrees, uTreesN; varying vec2 vUv; varying vec3 vP, vEye, vTint, vR, vU, vF, vC; varying float vH, vIn;
void main() {
  vec4 t = texture2D(uTrees, vUv); vec2 px = vUv * vec2(textureSize(uTrees, 0)); float lod = max(0., .5 * log2(max(dot(dFdx(px), dFdx(px)), dot(dFdy(px), dFdy(px))))), a = t.a * (1. + lod * .22);
  a = clamp((a - .42) / max(fwidth(a), .0001) + .5, 0., 1.);
#ifdef HARD
  if (a < .5) discard; a = 1.;
#else
  if (a < .02) discard;
#endif
  vec3 n = texture2D(uTreesN, vUv).rgb * 2. - 1., N = normalize(vR * n.x + vU * n.y + vF * n.z), V = vEye - vP; float d = length(V);
  vec3 col = t.rgb * vTint * 1.25; float s = dot(N, uSun), sh = shade(mix(vC, vP, .35) * uUnit, vec3(0.)), low = mix(1., mix(.30, 1., smoothstep(.05, .62, vH)), vIn);
  // Liscie przepuszczaja swiatlo: od slonca korona swieci, a pod swiatlo ma jasny brzeg.
  float through = pow(max(dot(normalize(-V), uSun), 0.), 3.) * .55;
  vec3 o = col * (uSunC * .3183 * (max(s * .72 + .28, 0.) + through * vec3(1.1, 1.2, .5)) * sh * low * 1.15 + uFill * (.62 + .38 * N.y) * low + local(vP, N) * .55);
  gl_FragColor = vec4(mist(o, -V, d), a);
  ${FINISH}
}` });

// ---- Woda, slupy, plot ------------------------------------------------------------------------------------------

const waterMaterial = () => new Shader({ uniforms: own({ uTime: shared.uTime }), vertexShader: `${EYE} void main() { vP = position; vEye = eye(); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }`, fragmentShader: K ? K.cienie.rzeka(HEAD, FINISH) : /* glsl */`
${HEAD}
uniform float uTime; varying vec3 vP, vEye;
float ripple(vec2 q) { return texture(uDetail, vec3(q / 19. + uTime * vec2(.010, .004), 13.)).a * .6 + texture(uDetail, vec3(q.yx / 7.3 - uTime * vec2(.013, .008), 13.)).b * .4; }
void main() {
  vec3 V = vEye - vP; float d = length(V), e = .35 + d * .004; vec2 q = vP.xz; float h = ripple(q); vec3 N = normalize(vec3((h - ripple(q + vec2(e, 0.))) / e * .20, 1., (h - ripple(q + vec2(0., e))) / e * .20)), v = V / d, R = reflect(-v, N); R.y = abs(R.y);
  float f = .02 + .98 * pow(1. - max(dot(N, v), 0.), 5.), g = pow(max(dot(R, uSun), 0.), 340.);
  // Przy brzegu odbija sie ciemna sciana lasu.
  vec3 back = mix(uGround * .45, heaven(R, 2.5), smoothstep(.02, .16, R.y)); vec3 o = vec3(.010, .020, .017) * (uFill * 2.2 + uSunC * .35) + back * f + uSunC * g * 1.6;
  gl_FragColor = vec4(mist(o, -V, d), 1.);
  ${FINISH}
}` });
const plainMaterial = () => new Shader({ vertexColors: true, uniforms: own({}), vertexShader: `${EYE} varying vec3 vN, vC; void main() { vP = position; vN = normal; vC = color; vEye = eye(); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }`, fragmentShader: /* glsl */`
${HEAD}
varying vec3 vP, vN, vC, vEye;
void main() { vec3 N = normalize(vN), V = vEye - vP; bool lamp = vC.r > 1.5; vec3 c = lamp ? vec3(.05, .06, .07) : vC; vec3 o = c * (uSunC * max(dot(N, uSun), 0.) * .3183 * shade(vP * uUnit, N) + uFill * (.8 + .2 * N.y) + local(vP, N) * .5); if (lamp) o += vec3(1.5, .95, .45) * uNight * step(2.5, vC.r) + heaven(reflect(-normalize(V), N), 4.) * .25; gl_FragColor = vec4(mist(o, -V, length(V)), 1.);
  ${FINISH}
}` });
const meshMaterial = () => new Shader({ side: THREE.DoubleSide, transparent: true, depthWrite: false, uniforms: own({}), vertexShader: `${EYE} varying vec2 vUv; void main() { vP = position; vUv = uv; vEye = eye(); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }`, fragmentShader: (K ? K.cienie.plot : f => f)(/* glsl */`
${HEAD}
varying vec3 vP, vEye; varying vec2 vUv;
void main() { vec2 q = mat2(.7071, .7071, -.7071, .7071) * vUv / .06, w = fwidth(q); float s = max(w.x, w.y), r = .07; vec2 l = abs(fract(q) - .5); float a = max(smoothstep(.5 - r - s, .5 - r, l.x), smoothstep(.5 - r - s, .5 - r, l.y)); a = mix(a * .9, .20, smoothstep(.35, 1.1, s)); vec3 V = vEye - vP; vec3 o = vec3(.34, .36, .36) * (uSunC * .20 * shade(vP * uUnit, vec3(0.)) + uFill + local(vP, vec3(0., 1., 0.)) * .4); gl_FragColor = vec4(o, a);
  ${FINISH}
}`) });

/** Proste bryly swiata w metrach: slupy, domy, przewody. */
class Shapes {
  constructor() { this.p = []; this.n = []; this.c = []; }
  quad(a, b, c, d, rgb) { const u = V().subVectors(b, a), v = V().subVectors(d, a), n = u.cross(v).normalize(); for (const q of [a, b, c, a, c, d]) { this.p.push(q.x, q.y, q.z); this.n.push(n.x, n.y, n.z); this.c.push(...rgb); } }
  bar(a, b, w, rgb) { a = V(...a); b = V(...b); const d = V().subVectors(b, a).normalize(), u = (Math.abs(d.y) < 0.9 ? V(0, 1, 0) : V(1, 0, 0)).cross(d).normalize().multiplyScalar(w / 2), v = V().crossVectors(d, u), k = [[1, 1], [-1, 1], [-1, -1], [1, -1]].map(([i, j]) => u.clone().multiplyScalar(i).addScaledVector(v, j)); for (let i = 0; i < 4; i++) { const e = k[i], f = k[(i + 1) % 4]; this.quad(a.clone().add(f), a.clone().add(e), b.clone().add(e), b.clone().add(f), rgb); } }
  geometry() { const g = new THREE.BufferGeometry(); for (const [k, a] of [['position', this.p], ['normal', this.n], ['color', this.c]]) g.setAttribute(k, new THREE.Float32BufferAttribute(a, 3)); return g; }
}
const STEEL = [0.30, 0.31, 0.31];
/** Slup kratowy linii 220 kV: zwezajacy sie trzon i trzy poprzeczki. Zwraca miejsca zawieszenia przewodow. */
function pylon(s, x, y, z, turn, h = 34) {
  const u = Math.cos(turn), v = Math.sin(turn), at = (a, b, c) => [x + a * u - c * v, y + b, z + a * v + c * u], W = t => t < 0.62 ? 3.1 - 2.35 * t / 0.62 : 0.75 - 0.35 * (t - 0.62) / 0.38, n = 9, hang = [];
  for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) for (let k = 0; k < n; k++) { const t = k / n, q = (k + 1) / n; s.bar(at(a * W(t), h * t, b * W(t)), at(a * W(q), h * q, b * W(q)), 0.20, STEEL); }
  for (let k = 0; k < n; k++) { const t = k / n, q = (k + 1) / n, p = W(t), r = W(q); for (const e of [-1, 1]) { s.bar(at(-p, h * t, e * p), at(r, h * q, e * r), 0.10, STEEL); s.bar(at(p, h * t, e * p), at(-r, h * q, e * r), 0.10, STEEL); s.bar(at(e * p, h * t, -p), at(e * r, h * q, r), 0.10, STEEL); s.bar(at(e * p, h * t, p), at(e * r, h * q, -r), 0.10, STEEL); } }
  for (const [t, l] of [[0.64, 5.2], [0.79, 7.0], [0.94, 4.6]]) for (const e of [-1, 1]) { const Y = h * t; for (const c of [-0.5, 0.5]) { s.bar(at(e * 0.5, Y, c), at(e * l, Y + 0.5, 0), 0.13, STEEL); s.bar(at(e * 0.5, Y + 1.7, c), at(e * l, Y + 0.6, 0), 0.10, STEEL); } s.bar(at(e * l, Y + 0.5, 0), at(e * l, Y - 1.6, 0), 0.14, [0.16, 0.20, 0.19]); hang.push(at(e * l, Y - 1.6, 0)); }
  hang.push(at(0, h, 0)); return hang;
}
/** Zwis przewodu miedzy dwoma slupami jako kreski. */
function wire(p, a, b, sag, n = 14) { let l = null; for (let k = 0; k <= n; k++) { const t = k / n, q = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t - sag * 4 * t * (1 - t), a[2] + (b[2] - a[2]) * t]; if (l) p.push(...l, ...q); l = q; } }
function cottage(s, x, y, z, turn, r) {
  const u = Math.cos(turn), v = Math.sin(turn), at = (a, b, c) => V(x + a * u - c * v, y + b, z + a * v + c * u), a = 4 + r() * 2.4, d = 3.6 + r() * 1.2, h = 3 + r() * 2.2, t = h + d * 0.85, wall = [[0.52, 0.49, 0.42], [0.60, 0.58, 0.53], [0.45, 0.33, 0.24]][Math.floor(r() * 3)], tile = [[0.26, 0.10, 0.065], [0.13, 0.12, 0.12], [0.30, 0.15, 0.09]][Math.floor(r() * 3)], e = 0.5;
  s.quad(at(-a, -2, d), at(a, -2, d), at(a, h, d), at(-a, h, d), wall); s.quad(at(a, -2, -d), at(-a, -2, -d), at(-a, h, -d), at(a, h, -d), wall); for (const k of [-1, 1]) { const p = [at(k * a, -2, k * d), at(k * a, -2, -k * d), at(k * a, h, -k * d), at(k * a, h, k * d)]; s.quad(...p, wall); s.quad(at(k * a, h, k * d), at(k * a, h, -k * d), at(k * a, t, 0), at(k * a, t, 0), wall); }
  s.quad(at(-a - e, h - e * 0.85, d + e), at(a + e, h - e * 0.85, d + e), at(a + e, t, 0), at(-a - e, t, 0), tile); s.quad(at(a + e, h - e * 0.85, -d - e), at(-a - e, h - e * 0.85, -d - e), at(-a - e, t, 0), at(a + e, t, 0), tile);
  for (const k of [-1, 1]) for (const q of [-0.5, 0.1, 0.6]) { const w = 0.55, g = r() < 0.45 ? 3 : 2, y0 = h * 0.35; s.quad(...[[-w, 0], [w, 0], [w, 1.3], [-w, 1.3]].map(([i, j]) => at(k * (q * a + i), y0 + j, k * (d + 0.03))), [g, 0, 0]); }
}
export function random(seed) { let a = seed >>> 0; return () => { a = a + 0x6d2b79f5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; }

export class World {
  constructor(renderer) {
    this.renderer = renderer; this.root = new THREE.Group(); this.root.matrixAutoUpdate = true; this.ground = new Ground(); this.key = 'day'; this.now = null; this.shown = true;
    shared.uSkyA.value = files['niebo-dzien']; shared.uSkyB.value = files['niebo-zmierzch'];
    this.sky = new THREE.Mesh(new THREE.IcosahedronGeometry(1, 2), skyMaterial()); this.sky.renderOrder = 3;
    this.plan = document.createElement('canvas'); this.plan.width = this.plan.height = tier.plan;
    this.sheet = new THREE.CanvasTexture(this.plan); Object.assign(this.sheet, { flipY: false, anisotropy: tier.light ? 2 : 8 });
    const u = this.u = { uPlan: { value: this.sheet }, uSheet: { value: Math.log2(this.plan.width) }, uSize: { value: 200 }, uPit: { value: Array.from({ length: 4 }, () => new THREE.Vector4(0, 0, 0, 0)) }, uDig: { value: 1e6 }, uScorch: { value: new THREE.Vector4(0, 0, 1, 0) } };
    this.land = new THREE.Mesh(new THREE.BufferGeometry(), landMaterial({ ...u, uSmooth: { value: 0 } })); this.slope = new THREE.Mesh(new THREE.BufferGeometry(), landMaterial({ ...u, uSmooth: { value: 1 } }));
    this.pit = new THREE.Mesh(new THREE.BufferGeometry(), pitMaterial({ uPit: u.uPit, uDig: u.uDig, uDeep: { value: 70 } }));
    this.water = new THREE.Mesh(new THREE.PlaneGeometry(2 * EDGE, 640).rotateX(-Math.PI / 2).translate(0, SEA, -550), waterMaterial());
    this.plain = new THREE.Mesh(new THREE.BufferGeometry(), plainMaterial()); this.lines = new THREE.LineSegments(new THREE.BufferGeometry(), new Shader({ transparent: true, depthWrite: false, uniforms: own({}), vertexShader: `${EYE} void main() { vP = position; vEye = eye(); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }`, fragmentShader: `uniform vec3 uFill; varying vec3 vP, vEye; void main() { float d = distance(vP, vEye); gl_FragColor = vec4(uFill * .16, .8 * exp(-d / 420.)); ${FINISH} }` }));
    this.fence = new THREE.Mesh(new THREE.BufferGeometry(), meshMaterial()); this.fence.renderOrder = 6;
    const shapes = { uShape: { value: TREES.map(t => new THREE.Vector4(t[0], t[1], 0, 0)) }, uTint: { value: TREES.map(t => V(...t[2])) } };
    this.wood = new THREE.Mesh(new THREE.InstancedBufferGeometry(), woodMaterial(shapes));
    this.shade = new Shader({ side: THREE.DoubleSide, uniforms: { uTrees: { value: files.drzewa }, uUnit: shared.uUnit, uSun: shared.uSun, uView: { value: new THREE.Matrix4() }, ...shapes }, vertexShader: K ? K.cienie.drzewo('', true) : `uniform float uUnit; uniform vec3 uSun; uniform mat4 uView; ${WOOD}
void main() { float row; vec3 P = grow(uSun, row); gl_Position = uView * vec4(P * uUnit, 1.); }`, fragmentShader: K ? 'void main() { gl_FragColor = vec4(1.); }' : 'uniform sampler2D uTrees; varying vec2 vUv; void main() { if (texture2D(uTrees, vUv).a < .45) discard; gl_FragColor = vec4(1.); }' });
    this.dark = new THREE.Scene(); this.copse = new THREE.Mesh(this.wood.geometry, this.shade); this.copse.frustumCulled = false; this.dark.add(this.copse);
    this.dry = [this.land, this.slope, this.pit, this.water, this.plain, this.lines, this.fence, this.wood];
    this.deep(); for (const m of [this.sky, ...this.dry]) { m.frustumCulled = false; this.root.add(m); }
    this.water.renderOrder = 1; this.wood.renderOrder = 2;
  }
  /** Dno morza i drobiny w wodzie dookola okretu. */
  deep() {
    const g = new THREE.PlaneGeometry(1200, 1200, 90, 90).rotateX(-Math.PI / 2), p = g.attributes.position; for (let i = 0; i < p.count; i++) { const x = p.getX(i), z = p.getZ(i), r = Math.hypot(x, z); p.setY(i, 1.6 * Math.sin(x * 0.11 + 1) * Math.cos(z * 0.083) + 0.6 * Math.sin(x * 0.29 + z * 0.21) + 0.0002 * r * r); } g.computeVertexNormals();
    this.bed = new THREE.Mesh(g, new Shader({ uniforms: own({ uTime: shared.uTime, uDirt: { value: files.gleba } }), vertexShader: `${EYE} varying vec3 vN; void main() { vP = (modelMatrix * vec4(position, 1.)).xyz; vP = (uInv * vec4(vP, 1.)).xyz / uUnit; vN = normal; vEye = eye(); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }`, fragmentShader: /* glsl */`
${HEAD}
uniform float uTime; uniform sampler2D uDirt; varying vec3 vP, vN, vEye;
void main() { vec3 V = vEye - vP; float d = length(V); vec2 q = vP.xz; vec4 s = texture(uDetail, vec3(q / 2.7, 12.)), n = texture(uDetail, vec3(q / 37., 13.)); float r = .5 + .5 * sin(q.x * 5.2 + n.r * 9. + sin(q.y * .7) * 1.4);
  vec3 col = vec3(.30, .27, .20) * (.6 + .7 * s.r) * (.72 + .28 * r) * (.6 + .7 * n.b); vec2 c = q / 3.1; float k = pow(1. - abs(texture(uDetail, vec3(c / 6. + uTime * .006, 13.)).b * 2. - 1.), 9.) + pow(1. - abs(texture(uDetail, vec3(c.yx / 5. - uTime * .007, 13.)).b * 2. - 1.), 9.);
  gl_FragColor = vec4(veil(col * (uSunC * .3183 * shade(vP * uUnit, vec3(0., 1., 0.)) * (.55 + k * .9) + uFill * .8), d * uUnit), 1.);
  ${FINISH}
}` }));
    const m = 700, r = random(5), at = new Float32Array(m * 3); for (let i = 0; i < 3 * m; i++) at[i] = r(); const f = new THREE.BufferGeometry(); f.setAttribute('position', new THREE.BufferAttribute(at, 3));
    this.motes = new THREE.Points(f, new Shader({ transparent: true, depthWrite: false, uniforms: own({ uTime: shared.uTime }), vertexShader: `${EYE} uniform float uTime; varying float vA; void main() { vEye = eye(); vec3 b = vec3(46.), o = vEye - b * .5, q = position * b + vec3(uTime * .05, -uTime * .03, uTime * .02); vP = o + mod(q - o, b); vec4 p = projectionMatrix * modelViewMatrix * vec4(vP, 1.); gl_Position = p; float d = distance(vP, vEye); vA = smoothstep(23., 8., d) * smoothstep(.8, 2.5, d); gl_PointSize = clamp(60. / d, 1., 5.) * (.5 + fract(position.x * 91.)); }`, fragmentShader: 'varying float vA; void main() { float r = length(gl_PointCoord - .5); gl_FragColor = vec4(.42, .66, .66, smoothstep(.5, .1, r) * vA * .34); }' })); this.motes.renderOrder = 7;
    this.wet = [this.bed, this.motes]; for (const o of this.wet) { o.frustumCulled = false; this.root.add(o); }
  }

  // ---- Budowanie wokol elektrowni ------------------------------------------------------------------------------
  /** `c` to wynik `build`: `c.site` mowi, gdzie sa plot, droga i lampy (metry), a `c.feet` podaje obrysy budynkow. */
  set(plant, grunt) {
    const c = plant.c, M = c.M, U = plant.layout.unit, s = c.site; this.kind = M.hull ? 'sea' : M.engine ? 'space' : 'land'; if (K) K.uniforms.uRdza.value = this.kind === 'space' ? 0 : 1; this.unit = U; shared.uUnit.value = U; this.root.scale.setScalar(U); this.c = c; this.level = 0;
    if (this.kind === 'land') this._land(c, s, U, grunt); else if (this.kind === 'sea') { this.bed.position.y = (M.hull.y0 / U) - 11; }
    this.show(this.shown); this.when(this.key, true);
  }
  /** Siatka terenu. */
  grunt(c) {
    if (c.M.hull || c.M.engine) return null; const G = this.ground; G.knoll = c.site.knoll; if (K) return K.teren(G, EDGE);
    // Siatka gesta przy elektrowni i rzadka przy horyzoncie.
    const n = 150, w = [], P = [], N = [], I = []; for (let i = 0; i <= n; i++) { const t = i / n * 2 - 1, a = Math.abs(t); w.push(Math.sign(t) * EDGE * (0.045 * a + 0.955 * a ** 3.6)); }
    for (let j = 0; j <= n; j++) for (let i = 0; i <= n; i++) { const x = w[i], z = w[j], e = Math.max(2, Math.hypot(x, z) * 0.02), y = G.height(x, z); P.push(x, y - (Math.hypot(x, z) > EDGE * 0.9 ? 60 : 0), z); const q = V(G.height(x - e, z) - G.height(x + e, z), 2 * e, G.height(x, z - e) - G.height(x, z + e)).normalize(); N.push(q.x, q.y, q.z); }
    for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) { const a = j * (n + 1) + i; I.push(a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2); }
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(N, 3)); g.setIndex(I); return g;
  }
  _land(c, s, U, g = this.grunt(c)) {
    this.ground.knoll = s.knoll; this.land.geometry.dispose(); this.land.geometry = g;
    this._slope(c, U); this._pits(c); this._plan(c, s, U); this._forest(c, s, U); this._far(c, s, U);
    lampMap(s.posts);
  }
  /** Skarpa pod chlodnia: te same boki, co w makiecie na stole, ale porosniete prawdziwa trawa. */
  _slope(c, U) {
    const h = c.hill, g = new THREE.BufferGeometry(), P = [], N = [];
    if (h && K) K.skarpa(h, U, P, N); else if (h) {
      const { x0, x1, z0, z1, top, sl, right } = h, a = right ? x0 : x0 - sl, b = right ? x1 + sl : x1, put = (...q) => { const u = V().subVectors(q[1], q[0]), n = u.cross(V().subVectors(q[3], q[0])).normalize(); if (n.y < 0) n.negate(); for (const i of [0, 1, 2, 0, 2, 3]) { P.push(q[i].x / U, q[i].y / U, q[i].z / U); N.push(n.x, n.y, n.z); } };
      put(V(x0, top, z1), V(x1, top, z1), V(x1, top, z0), V(x0, top, z0)); put(V(a, 0, z1 + sl), V(b, 0, z1 + sl), V(x1, top, z1), V(x0, top, z1)); put(V(b, 0, z0 - sl), V(a, 0, z0 - sl), V(x0, top, z0), V(x1, top, z0));
      if (right) put(V(b, 0, z1 + sl), V(b, 0, z0 - sl), V(x1, top, z0), V(x1, top, z1)); else put(V(a, 0, z0 - sl), V(a, 0, z1 + sl), V(x0, top, z1), V(x0, top, z0));
    }
    g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(N, 3)); this.slope.material.side = THREE.DoubleSide; this.slope.geometry.dispose(); this.slope.geometry = g;
  }
  _pits(c) {
    const D = 74, P = [], N = [], S = [], I = this.u.uPit.value; I.forEach((v, i) => { const f = c.feet[i]; f ? v.set(...f) : v.set(1e7, 1e7, 1e7, 0); });
    c.feet.slice(0, 4).forEach(([a, b], i) => { const put = (n, ...q) => { for (const k of [0, 1, 2, 0, 2, 3]) { P.push(...q[k]); N.push(...n); S.push(i, i); } };
      put([0, 0, 1], [a, -D, 0], [b, -D, 0], [b, 0, 0], [a, 0, 0]); put([0, 1, 0], [a, -D, 1], [b, -D, 1], [b, -D, 0], [a, -D, 0]); put([1, 0, 0], [a, -D, 1], [a, -D, 0], [a, 0, 0], [a, 0, 1]); put([-1, 0, 0], [b, -D, 0], [b, -D, 1], [b, 0, 1], [b, 0, 0]); put([0, 0, -1], [b, -D, 1], [a, -D, 1], [a, 0, 1], [b, 0, 1]); });
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(N, 3)); g.setAttribute('aSide', new THREE.Float32BufferAttribute(S, 2)); this.pit.geometry.dispose(); this.pit.geometry = g; this.pit.material.uniforms.uDeep.value = D;
  }
  /** Plan zakladu z gory: asfalt w kanale czerwonym, beton w zielonym, brud i cien przy scianach w niebieskim. */
  _plan(c, s, U) {
    const S = s.half * 2, n = this.plan.width, g = this.plan.getContext('2d', { willReadFrequently: tier.light }), k = n / S; this.u.uSize.value = S; g.setTransform(1, 0, 0, 1, 0, 0); g.globalCompositeOperation = 'source-over'; g.fillStyle = '#000'; g.fillRect(0, 0, n, n); g.setTransform(k, 0, 0, k, n / 2, n / 2);
    g.globalCompositeOperation = 'lighter'; g.fillStyle = '#00f'; g.shadowColor = '#00f';
    for (const [a, b, e, f] of c.feet) { g.shadowBlur = 2.6 * k; g.fillRect(a / U, f / U, (b - a) / U, (e - f) / U); } g.shadowBlur = 0;
    const flat = (color, list) => { g.globalCompositeOperation = 'source-over'; for (const p of list) { g.save(); g.beginPath(); if (p.path) { g.lineWidth = p.w; g.lineJoin = 'round'; g.strokeStyle = '#000'; } else g.roundRect(p[0], p[1], p[2] - p[0], p[3] - p[1], p[4] ?? 0);
      g.globalCompositeOperation = 'multiply'; if (p.path) { p.path.forEach((q, i) => i ? g.lineTo(...q) : g.moveTo(...q)); g.strokeStyle = '#00f'; g.stroke(); g.globalCompositeOperation = 'lighter'; g.strokeStyle = color; g.stroke(); } else { g.fillStyle = '#00f'; g.fill(); g.globalCompositeOperation = 'lighter'; g.fillStyle = color; g.fill(); } g.restore(); } };
    flat('#0f0', s.slabs); flat('#f00', s.roads);
    // Farba: linie parkingu, osie drog i strzalki sa asfaltem i betonem naraz.
    g.globalCompositeOperation = 'lighter'; g.strokeStyle = '#0f0'; g.fillStyle = '#0f0'; for (const l of s.lines) { g.lineWidth = l.w ?? 0.12; g.setLineDash(l.dash ?? []); g.beginPath(); l.path.forEach((q, i) => i ? g.lineTo(...q) : g.moveTo(...q)); g.stroke(); } g.setLineDash([]); this.sheet.needsUpdate = true;
  }
  /** Drzewa z maski lasu: najblizsze na poczatku listy, zeby w goglach rysowac tylko te. */
  _forest(c, s, U) {
    const G = this.ground, r = random(23), T = [], f = s.fence, road = (x, z) => Math.abs(z - roadZ(x)) < 9, path = (x, z) => Math.abs(x - s.gate) < 8 && z > f[3] - 2 && z < roadZ(s.gate);
    const put = (x, z, k, inside, big = 1) => { const t = TREES[k], h = t[1] * (0.72 + 0.5 * r()) * big; T.push({ d: Math.hypot(x, z), a: [x, G.height(x, z), z, h], k: [k, r() < 0.5 ? 1 : 0, inside, r() * 2 - 1] }); };
    for (let ring = 0; ring < 3; ring++) { const e = [7.2, 11.5, 21][ring] * tier.wood, [lo, hi] = [[0, 330], [330, 900], [900, 2300]][ring], n = Math.ceil(hi / e); for (let j = -n; j <= n; j++) for (let i = -n; i <= n; i++) { const x = (i + r() - 0.5) * e, z = (j + r() - 0.5) * e, d = Math.hypot(x, z); if (d < lo || d >= hi || Math.abs(x) < 60 && z > 190 && z < 260 && ring < 1) continue; const m = G.read(x, z, 1); if (m < 0.35 + 0.4 * r() || r() > G.wild(x, z) || road(x, z) || path(x, z) || x > f[0] - 5 && x < f[2] + 5 && z > f[1] - 5 && z < f[3] + 5 || G.read(x, z, 2) > 0.1) continue;
      const mix = 0.5 + 0.5 * Math.sin(x / 83 + 1.3) * Math.cos(z / 97), q = r(), kind = q < 0.5 * mix + 0.1 ? Math.floor(r() * 2) : q < 0.62 ? 2 + Math.floor(r() * 2) : 4 + Math.floor(r() * 3); put(x, z, kind, m > 0.75 ? 1 : 0.35, [1, 1.12, 1.35][ring] * (0.7 + 0.3 * tier.wood)); } }
    // Pojedyncze drzewa i krzaki na lakach, przy plocie i na skarpie.
    for (let i = 0; i < 420; i++) { const a = r() * 6.283, d = 70 + 420 * r() ** 1.4, x = Math.cos(a) * d, z = Math.sin(a) * d, open = z > 40 && Math.abs(x) < 95; if (r() > G.wild(x, z) || road(x, z) || path(x, z) || G.read(x, z, 1) > 0.3 || G.read(x, z, 2) > 0.05 || x > f[0] - 3 && x < f[2] + 3 && z > f[1] - 3 && z < f[3] + 3 || s.knoll && Math.hypot(x - s.knoll.x, z - s.knoll.z) < 22) continue; put(x, z, open || r() < 0.72 ? 7 : 4 + Math.floor(r() * 3), 0); }
    for (const [x, z, k, q] of s.trees) { put(x, z, k, 0, q); }
    T.sort((a, b) => a.d - b.d); const g = new THREE.InstancedBufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute([-0.5, -0.5, 0, 0.5, -0.5, 0, 0.5, 0.5, 0, -0.5, 0.5, 0], 3)); g.setIndex([0, 1, 2, 0, 2, 3]);
    g.setAttribute('aTree', new THREE.InstancedBufferAttribute(new Float32Array(T.flatMap(t => t.a)), 4)); g.setAttribute('aKind', new THREE.InstancedBufferAttribute(new Float32Array(T.flatMap(t => t.k)), 4)); g.instanceCount = T.length;
    // Cien rzucaja tylko drzewa blisko; ich siatka uzywa tych samych buforow.
    this.wood.geometry.dispose(); this.copse.geometry.dispose(); this.wood.geometry = g; const near = this.copse.geometry = new THREE.InstancedBufferGeometry(); near.setIndex(g.index); Object.assign(near.attributes, g.attributes); near.instanceCount = T.filter(t => t.d < 130).length; this.trees = T.length; if (K) { g.dispose(); [this.wood.geometry, this.copse.geometry] = K.drzewa(this.las ??= { mesh: this.wood }, T); } this.few(this.sparse);
  }
  /** To, co widac z daleka: linia wysokiego napiecia, dom przy domu za lasem i siatka plotu. */
  _far(c, s, U) {
    const G = this.ground, q = new Shapes(), W = [], r = random(77), [x0, z0] = s.line, dx = 0.5, dz = -0.866; let last = c.yard?.map(p => p.map(v => v / U)) ?? null;
    for (let k = 0; k < 13; k++) { const t = k * 270, x = x0 + dx * t, z = z0 + dz * t, h = pylon(q, x, G.height(x, z), z, Math.atan2(dz, dx) + Math.PI / 2, k ? 35 : 27); if (k === 2) this.mast = [x, G.height(x, z) + 27, z]; if (last) last.forEach((a, i) => { const b = h[last.length === 3 ? [2, 0, 4][i] : i]; wire(W, a, b, k ? 9 : 1.2); }); last = h; }
    for (let k = 0; k < 90; k++) { const x = (r() < 0.6 ? 1 : -1) * (380 + r() * 1700), z = roadZ(x) + (r() < 0.5 ? -1 : 1) * (15 + r() * 26); if (G.read(x, z, 1) > 0.25 || G.read(x, z, 2) > 0) continue; cottage(q, x, G.height(x, z), z, (r() < 0.5 ? 0 : Math.PI / 2) + r() * 0.3, r); }
    // Slupki przy drodze i barierki sa drobne, wiec starczy kilka kresek.
    this.plain.geometry.dispose(); this.plain.geometry = q.geometry(); this.lines.geometry.dispose(); this.lines.geometry = new THREE.BufferGeometry(); this.lines.geometry.setAttribute('position', new THREE.Float32BufferAttribute(W, 3));
    const f = s.fence, P = [], T = [], h = 2.5, side = (a, b) => { const l = Math.hypot(b[0] - a[0], b[1] - a[1]); for (const [i, j] of [[0, 0], [1, 0], [1, 1], [0, 0], [1, 1], [0, 1]]) { P.push(a[0] + (b[0] - a[0]) * i, 0.06 + h * j, a[1] + (b[1] - a[1]) * i); T.push(l * i, h * j); } };
    for (const [a, b] of s.sides) side(a, b); const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute(T, 2)); this.fence.geometry.dispose(); this.fence.geometry = g;
  }

  // ---- Co klatke -----------------------------------------------------------------------------------------------
  /** Na prawdziwym stole (AR) swiat znika i wraca swiatlo pokoju. */
  show(v) { this.shown = v; this.root.visible = v; for (const m of this.dry) m.visible = this.kind === 'land'; for (const m of this.wet) m.visible = this.kind === 'sea'; this.sky.material.uniforms.uPlace.value = { land: 0, sea: 1, space: 2 }[this.kind] ?? 0; }
  /** Pora dnia: 'day', 'dusk' albo 'night'. Pod woda i w kosmosie pory nie ma. */
  when(key, now) { this.key = key; this.to = !this.shown ? null : TIMES[this.kind === 'land' ? key : this.kind]; if (now) this.now = null; this.moving = true; }
  /** Plynne przejscie miedzy porami; zwraca, czy slonce przesunelo sie na tyle, ze trzeba policzyc cienie. */
  tick(dt) {
    const clear = this.to; if (!this.moving) return false; this.moving = false;
    if (!clear) { // Pokoj z lampa nad stolem.
      Object.assign(base, { sun: [2.75, 2.4, 1.95], fill: [0.30, 0.38, 0.52], amb: [1, 1, 1], lamps: 1, table: true }); shared.uSun.value.set(-0.5, 0.82, 0.62).normalize(); shared.uEnv.value.set(0, 0, 1, 0); shared.uVeil.value.set(0, 0, 0, 0); posts.night.value = 0; this.renderer.toneMappingExposure = 1; this.now = null; return true;
    }
    const { storm } = this, t = this.gale && storm && this.kind === 'land' ? storm.dull(clear, this.gale) : clear, fresh = !this.now, k = fresh ? 1 : 1 - Math.exp(-dt * 2.2), n = this.now ??= { sun: t.sun.clone(), v: {} }, mix = (name, to) => { const a = n.v[name]; if (fresh || !a) return n.v[name] = [...to]; let far = 0; to.forEach((b, i) => { a[i] += (b - a[i]) * k; far = Math.max(far, Math.abs(b - a[i])); }); if (far > 1e-3) this.moving = true; return a; };
    const was = shared.uSun.value.clone(); n.sun.lerp(t.sun, k).normalize(); if (n.sun.distanceTo(t.sun) > 2e-3) this.moving = true; else n.sun.copy(t.sun);
    Object.assign(base, { sun: mix('light', t.light), fill: mix('fill', t.fill), amb: mix('amb', t.amb), lamps: mix('lamps', [t.lamps])[0], table: false }); shared.uSun.value.copy(n.sun); if (K?.niebo(this.key, k)) this.moving = true; const e = mix('env', [t.mix, t.gain, t.stars, t.posts, t.show]);
    shared.uEnv.value.set(e[0], 0.2369, e[1], 1); shared.uSkyT.value.setRGB(...mix('tint', t.tint)); shared.uGround.value.setRGB(...mix('ground', t.ground)); posts.haze.value.setRGB(...mix('haze', t.haze ?? [0, 0, 0])); this.sky.material.uniforms.uStars.value = e[2]; posts.night.value = e[3]; this.renderer.toneMappingExposure = e[4];
    posts.thick.value = 3800 - 2750 * (storm?.v ?? 0);
    if (storm?.flash > 0.002) { const f = storm.flash * (0.35 + Math.min(1, 2 * base.fill[1])); base.fill = base.fill.map((v, i) => v + f * [0.62, 0.72, 0.95][i]); posts.haze.value.r += 0.10 * f; posts.haze.value.g += 0.12 * f; posts.haze.value.b += 0.17 * f; this.moving = true; } // Blyskawica rozjasnia cala okolice.
    if (this.kind === 'sea') shared.uVeil.value.set(0.010, 0.062, 0.078, 1 / (58 * this.unit)); else shared.uVeil.value.set(0, 0, 0, 0);
    shared.uSea.value = this.kind === 'sea' ? 1 : 0; return fresh || was.distanceTo(shared.uSun.value) > 1e-4;
  }
  /** Miasto na horyzoncie: `on` mowi, jaka jego czesc ma prad. Wczytuje sie chwile po elektrowni. */
  people(dt, on) {
    if (this.kind !== 'land') return; if (this.town) { if (this.town.tick(dt, on)) this.stirred = (this.stirred ?? 0) + 1; return; } this.idle = (this.idle ?? 0) + dt; if (this.idle < 1.2 || this.asked) return; this.asked = true;
    import('./town.js').then(({ Town }) => { const t = this.town = new Town(this); t.root.visible = this.kind === 'land'; this.dry.push(t.root); this.root.add(t.root); this.stirred = (this.stirred ?? 0) + 1; }).catch(e => console.error(e));
  }
  /** Pogoda: `v` to sila burzy 0..1, `grid` mowi, czy siec stoi, a `say` oddaje dzwieki. */
  weather(dt, v, grid, say) {
    if (this.kind !== 'land') v = 0; const q = Math.round(v * 20) / 20, s = this.storm; if (q !== (this.gale ?? 0)) { this.gale = q; this.moving = true; } if (s) { s.step(dt, v, grid, say); if (s.flash > 0.002) this.moving = true; return; } if (!(v > 0) || this.sent) return; this.sent = true;
    import('./storm.js').then(({ Storm, dull }) => { const s = this.storm = new Storm(this); s.dull = dull; s.grid = true; this.root.add(s.root); this.moving = true; }).catch(e => console.error(e));
  }
  /** W goglach dwoje oczu rysuje las osobno, wiec stoi w nim tylko blizsza czesc drzew; dal ma barwe lasu z mapy. */
  few(v) { this.sparse = v; if (K) return K.przerzedz(this.las ?? {}, v); this.wood.geometry.instanceCount = v ? Math.min(this.trees, 5200) : this.trees; }
  /** Wykop idzie za plaszczyzna ciecia; gdy cos przed nia stoi cale, ziemia zostaje. */
  dig(z) { this.u.uDig.value = z; }
  /** Najnizsze miejsce dla kamery, w metrach. */
  floor(x, z) { return this.kind === 'land' ? Math.max(this.ground.height(x, z), SEA) + 1.6 : this.kind === 'sea' ? this.bed.position.y + 3 : -1e6; }
}
