// Wyglad: jeden material na cala makiete, jej swiatlo i cienie, faktury liczone na karcie graficznej.
// Swiatlo liczy sie w ukladzie makiety, wiec cienie zostaja na miejscu, gdy ktos ja obraca albo powieksza.
import * as THREE from 'three';
import { Shader, tier } from './tier.js';
import { K } from './styl.js';

/** Ile najwyzej otworow maja sciany; `dziury.sa` wlacza je w shaderach nastepnej elektrowni. */
export const OTWORY = 12;
export const dziury = { sa: false };
/** Wspolne dla wszystkich materialow; `uCut[g]` to polozenie plaszczyzny ciecia grupy `g` (GROUP w `solid.js`). */
export const shared = {
  uCut: { value: new Float32Array(9).fill(1e6) },
  // Ile sekund temu byl ktory wybuch; ujemne to wcale. I to, co z kawalkow ma sie stac.
  uWreck: { value: new Float32Array(5).fill(-1) }, uParts: { value: null },
  uInv: { value: new THREE.Matrix4() },
  uDetail: { value: null },
  uBakeA: { value: null }, uBakeB: { value: null }, uBakeMix: { value: 0 }, uBakeK: { value: 1 }, uBakeL: { value: null },
  uShade: { value: null }, uShadeM: { value: new THREE.Matrix4() }, uTexel: { value: 1 },
  uSun: { value: new THREE.Vector3(-0.5, 0.82, 0.62).normalize() },
  uSunC: { value: new THREE.Color(2.75, 2.4, 1.95) },
  uFill: { value: new THREE.Color(0.30, 0.38, 0.52) },
  uLamps: { value: 1 }, uAmb: { value: new THREE.Color(1, 1, 1) }, uRuin: { value: 0 },
  uGlow: { value: new THREE.Color(0, 0, 0) },
  // Woda i para w barwach schematu 2D: tylko w elektrowniach, ktore maja byc z nim zgodne (`zgodnie.js`).
  uJasno: { value: 0 },
  // Swiat dookola: dwa zdjecia nieba i przejscie miedzy nimi (x), obrot (y), jasnosc (z), a w ma byc 1, gdy swiat jest; barwa nieba, ziemi w odbiciach i mgly z gestoscia.
  uSkyA: { value: null }, uSkyB: { value: null }, uEnv: { value: new THREE.Vector4(0, 0, 1, 0) }, uSkyT: { value: new THREE.Color(1, 1, 1) }, uGround: { value: new THREE.Color(0.1, 0.1, 0.08) }, uVeil: { value: new THREE.Vector4(0, 0, 0, 0) },
  // Ile swiatla pada na pare i dym.
  uAir: { value: new THREE.Color(1, 1, 1) },
  uUnit: { value: 20 }, uSea: { value: 0 },
  // Ogien albo stop: miejsce i zasieg, barwa, a do tego os i promien pomieszczenia, z ktorego swiatlo nie wychodzi.
  uFire: { value: new THREE.Vector4() }, uFireC: { value: new THREE.Color(0, 0, 0) }, uFlash: { value: new THREE.Color(0, 0, 0) },
  // Sadza po wybuchu: srodek x i y, zasieg, sila.
  uBurn: { value: new THREE.Vector4(0, 0, 1, 0) }, uFireIn: { value: new THREE.Vector2(0, 1e5) },
  // Obrys bryl w plaszczyznie ciecia: x i y makiety na piksele i polozenie plaszczyzny, dla ktorej jest policzony.
  uMask: { value: null }, uMaskA: { value: new THREE.Vector4() }, uMaskZ: { value: 1e9 },
  uState: { value: null },
  uTime: { value: 0 },
  // Otwory w scianach i w obudowie (tylko w modelu zgodnym ze schematem): x0, y0, x1, y1 i zakres z; pusty ma x0 > x1.
  uOtwory: { value: Array.from({ length: OTWORY }, () => new THREE.Vector4(1, 0, 0, 0)) }, uOtworyZ: { value: Array.from({ length: OTWORY }, () => new THREE.Vector2()) },
  ...K?.uniforms,
};

/** Swiatlo pory dnia, zanim awaria zgasi lampy: ustawia je `world.js`, a nanosi `havoc.js`. `table` to pokoj z prawdziwym stolem. */
export const base = { sun: [2.75, 2.4, 1.95], fill: [0.30, 0.38, 0.52], amb: [1, 1, 1], lamps: 1, table: true, rich: true, dom: 0 }; // `dom`: 1, gdy gracz stoi w srodku modelu; oko przywyka do polmroku, wiec lampy i odbite swiatlo sa mocniejsze.

/**
 * Plaszczyzna ciecia: karta odcina trojkaty sama (`gl_ClipDistance`), a gdy nie umie, piksele odrzuca shader.
 * Pierwszy sposob jest szybszy, bo zasloniete piksele odpadaja przed liczeniem barwy, i ma gladka krawedz.
 */
const CLIP = 0x3000;
let clips = false;
/** Sprawdza na jednym pikselu, czy karta naprawde odcina: same zapewnienia przegladarki nie wystarcza. Zwraca, czy odpowiedz sie zmienila. */
export function prepare(renderer) {
  const was = clips; clips = renderer.extensions.has('WEBGL_clip_cull_distance');
  if (!clips) return was;
  const t = new THREE.WebGLRenderTarget(1, 1, { depthBuffer: false }), scene = new THREE.Scene(), px = new Uint8Array(4), z = { value: 1 };
  const m = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), new Shader(cutting({ vertexShader: `out highp float gl_ClipDistance[1]; uniform float uZ; void main() { gl_Position = vec4(position.xy, 0., 1.); gl_ClipDistance[0] = uZ + 2. * position.x; }`, fragmentShader: 'void main() { gl_FragColor = vec4(1.); }', uniforms: { uZ: z }, depthTest: false, depthWrite: false })));
  m.frustumCulled = false; clipped(m); scene.add(m);
  const seen = v => { z.value = v; offscreen(renderer, t, () => { renderer.setClearColor(0, 0); renderer.clear(); renderer.render(scene, new THREE.Camera()); renderer.readRenderTargetPixels(t, 0, 0, 1, 1, px); }); return px[0] > 0; };
  clips = seen(1) && !seen(-1);
  m.geometry.dispose(); m.material.dispose(); t.dispose();
  return clips !== was;
}
/** Wlacza ciecie na czas rysowania siatki `m`; `before` moze jeszcze cos ustawic dla kamery. */
export function clipped(m, before) {
  m.onBeforeRender = (renderer, scene, camera) => { if (clips) renderer.getContext().enable(CLIP); before?.(camera, m); };
  m.onAfterRender = renderer => { if (clips) renderer.getContext().disable(CLIP); };
}
const cutting = o => (clips ? { ...o, extensions: { clipCullDistance: true }, defines: { ...o.defines, CLIPS: 1 } } : o);
/**
 * Gdzie jest wierzcholek i ktora plaszczyzna go ucina. Wyposazenie, ktore nigdy sie nie przecina, idzie za podloga, gdy noz
 * wejdzie glebiej niz srodek makiety, a kawalki wybuchu leca do swojego miejsca na ziemi i tam zostaja.
 */
export const PLACE = /* glsl */`
uniform float uCut[9]; uniform float uWreck[5]; uniform highp sampler2D uParts;
attribute vec4 aSkin; attribute float aPart;
#ifdef CLIPS
out highp float gl_ClipDistance[1];
#endif
// Na tym, co przelecialo przez kule ognia, zostaje sadza i kurz.
float flown = 0.;
vec4 part(int k) { int t = int(aPart + .5) * 4 + k; return texelFetch(uParts, ivec2(t & 255, t >> 8), 0); }
vec3 spin(vec3 v, vec3 a, float q) { float c = cos(q), s = sin(q); return v * c + cross(a, v) * s + a * dot(a, v) * (1. - c); }
float place(inout vec3 P, inout vec3 N) {
  float cut = uCut[int(aSkin.w + .5)];
  if (aPart < .5) return cut;
  vec4 a = part(0), b = part(1);
  if (b.x > .5) {
    float h = uCut[int(b.x - .5)]; // za podloga albo sciana
    if (b.y > .5) { if (h < b.z) cut = -1e6; } else if (h < -4.) cut = min(cut, h + clamp((h + 16.) / 12., 0., 1.) * 300.);
  }
  bool hid = a.w > 7.5; float k = hid ? a.w - 8. : a.w, t = k > .5 ? uWreck[int(k - .5)] : -1.;
  vec4 d = part(3); if (t < 0. || hid && t < d.w) { if (hid) cut = -1e6; } else {
    // Lot po paraboli, a po upadku jeszcze krotki podskok do miejsca, w ktorym kawalek zostaje.
    vec4 c = part(2); float u = clamp((t - d.w) / b.w, 0., 1.), v = clamp((t - d.w - b.w) / (.12 + .16 * b.w), 0., 1.), q = d.z * (.88 * u + .12 * v); vec3 e = vec3(d.x, 0., d.y), l = c.xyz; l.xz -= (c.xz - a.xz) * .07 * (1. - v);
    flown = u; P = spin(P - a.xyz, e, q) + mix(a.xyz, l, u) + vec3(0., c.w * 4. * (u * (1. - u) + .045 * v * (1. - v)), 0.); N = spin(N, e, q);
    // Z tego, co noz zabral, zostaje to, co spadlo na ziemie przed makieta: ziemi noz nie rusza.
    if (b.y < .5) cut = (u < .22 ? a.z : c.y < 30. ? -1e5 : c.z) > cut ? -1e6 : 1e6;
  }
  return cut;
}`;
const CLIPPED = (z, cut) => `
#ifdef CLIPS
  gl_ClipDistance[0] = ${cut} - ${z};
#endif`;

const LAMPY = /* glsl */`
uniform vec3 uSun, uSunC, uFill;
uniform highp sampler2DShadow uShade;
uniform mat4 uShadeM;
uniform float uTexel;
uniform sampler2D uSkyA, uSkyB; uniform vec4 uEnv, uVeil; uniform vec3 uSkyT, uGround;
// Niebo ze zdjecia: pas od zenitu do czterech stopni pod horyzontem, jasnosc zapisana logarytmem.
vec3 heaven(vec3 d, float lod) {
  vec2 u = vec2(atan(d.z, d.x) * .159155 + uEnv.y, 1. - acos(clamp(d.y, -.06, 1.)) / 1.64061);
  vec3 c = uEnv.x < 1. ? textureLod(uSkyA, u, lod).rgb : vec3(0.); if (uEnv.x > 0.) c = mix(c, textureLod(uSkyB, u, lod).rgb, uEnv.x);
  return (exp2(c * 7.01123) - 1.) * .125 * uEnv.z * uSkyT;
}
// Otoczenie, ktore odbija sie w metalu i szkle: niebo nad horyzontem i ziemia pod nim, a na prawdziwym stole jasny pokoj.
vec3 room(vec3 d, float r) {
  float w = .06 + r; vec3 c;
  if (uEnv.w > .5) c = mix(uGround, heaven(vec3(d.x, max(d.y, .03), d.z), 1.5 + 7. * r), smoothstep(-w, w * .7, d.y));
  else {
  c = mix(vec3(.060, .055, .055), vec3(.16, .20, .28), smoothstep(-w, w, d.y));
  c += vec3(.95, .90, .80) * smoothstep(.70 - .45 * r, .86 + .3 * r, dot(d, uSun)) * (1.25 - .85 * r);
  float band = smoothstep(.02 - w, .16, d.y) * smoothstep(.62 + w, .34, d.y);
  c += vec3(.50, .62, .78) * band * smoothstep(.1 - r, .8, -d.x * .55 + d.z * .7) * (.75 - .4 * r);
  }
  return c;
}
/** Mgla: dal albo woda dookola okretu, droga w jednostkach rysunku. */
vec3 veil(vec3 c, float d) { return uVeil.w > 0. ? mix(uVeil.rgb, c, exp(-d * uVeil.w)) : c; }
float shade(vec3 P, vec3 N) {
  vec4 q = uShadeM * vec4(P + N * 2.2, 1.);
  vec3 c = q.xyz;
  if (any(lessThan(c.xy, vec2(0.))) || any(greaterThan(c.xy, vec2(1.)))) return 1.;
  c.z = min(c.z - .0009, .99999);
#ifdef LITE
  return .5 * (texture(uShade, c + vec3(.45 * uTexel, .25 * uTexel, 0.)) + texture(uShade, c - vec3(.45 * uTexel, .25 * uTexel, 0.)));
#else
  float t = uTexel * 1.15, s = texture(uShade, c) * .28;
  s += texture(uShade, c + vec3(t, .4 * t, 0.)) * .18;
  s += texture(uShade, c + vec3(-.4 * t, t, 0.)) * .18;
  s += texture(uShade, c + vec3(-t, -.4 * t, 0.)) * .18;
  s += texture(uShade, c + vec3(.4 * t, -t, 0.)) * .18;
  return s;
#endif
}
vec3 lit(vec3 col, vec3 N, vec3 V, float rough, float metal, vec3 amb, float sun) {
  vec3 F0 = mix(vec3(.04), col, metal), dif = col * (1. - metal);
  float nl = max(dot(N, uSun), 0.), nv = max(dot(N, V), .03);
  vec3 H = normalize(V + uSun);
  float a = max(rough * rough, .02), a2 = a * a, nh = max(dot(N, H), 0.), q = nh * nh * (a2 - 1.) + 1.;
  float D = a2 / (3.1416 * q * q), k = a * .5, G = .25 / ((nl * (1. - k) + k) * (nv * (1. - k) + k));
  vec3 F = F0 + (1. - F0) * pow(1. - max(dot(V, H), 0.), 5.);
  vec3 o = (dif / 3.1416 + F * min(D * G, 6.)) * uSunC * nl * sun;
  // Odbicie otoczenia z przyblizeniem Karisa.
  vec4 e = rough * vec4(-1., -.0275, -.572, .022) + vec4(1., .0425, 1.04, -.04);
  vec2 ab = vec2(-1.04, 1.04) * (min(e.x * e.x, exp2(-9.28 * nv)) * e.x + e.y) + e.zw;
  float open = clamp(dot(amb, vec3(1.1)), 0., 1.);
  o += room(reflect(-V, N), rough) * (F0 * ab.x + ab.y) * mix(.25, 1.25, open);
  return o + dif * amb;
}`;
/** Swiatlo wspolne dla bryl, wody i pary. */
export const LIGHT = K ? K.cienie.swiatlo(LAMPY) : LAMPY;

/** Przejscia przez sciany i obudowe. Otwor nalezy do scian (grupy ponizej 1.5), wiec niczego innego nie wycina. */
export const DZIURY = /* glsl */`
#ifdef OTWORY
uniform vec4 uOtwory[OTWORY]; uniform vec2 uOtworyZ[OTWORY];
bool dziura(vec3 p) { for (int i = 0; i < OTWORY; i++) { vec4 q = uOtwory[i]; if (p.x > q.x && p.x < q.z && p.y > q.y && p.y < q.w && p.z > uOtworyZ[i].x && p.z < uOtworyZ[i].y) return true; } return false; }
#endif`;
export const FINISH = /* glsl */`
#include <tonemapping_fragment>
#include <colorspace_fragment>`;

/** Stan modelu lezy w teksturze: cztery liczby na punkt, 64 punkty w wierszu. */
export const STATE = /* glsl */`
uniform highp sampler2D uState;
vec4 state(int o) { int t = o >> 2; return texelFetch(uState, ivec2(t & 63, t >> 6), 0); }`;

/** Barwa kasety po ulamku wypalenia, ta sama co `tint` w `scene_refuel.rs`. */
export const WYPALENIE = /* glsl */`
vec3 wypalenie(float t) { t = clamp(t > 1.5 ? t - 2. : t, 0., 1.) * 2.; return t < 1. ? mix(vec3(.482, .878, .541), vec3(.788, .541, .180), t) : mix(vec3(.788, .541, .180), vec3(.420, .227, .165), t - 1.); }`;
/** Ruch czesci ze stanu modelu: `least` pomija to, co tylko sie kreci. Bryla bez `aMove` stoi. */
const MOVE = /* glsl */`
attribute vec4 aMove;
${STATE}${WYPALENIE}
void move(inout vec3 P, inout vec3 N, float least) {
  if (aMove.z > 4.5) {
    // Suwnica i to, co nosi: cztery liczby obok siebie. 5 i 6: przesuniecie x, y i czy to widac; 7: lina od y do w (bryla ma wtedy wysokosc od 0 do 1).
    vec4 q = state(int(aMove.w + .5)); P.x += q.x; if (aMove.z > 6.5 && aMove.z < 7.5) P.y = mix(q.y, q.w, P.y); else P.y += q.y;
    if (q.z < .5) P = vec3(0., -1e5, 0.); return;
  }
  if (aMove.z < least || least > 0. && aMove.z > 3.5) return;
  // aMove: srodek x i y, sposob ruchu, miejsce w tablicy stanu.
  float s = state(int(aMove.w + .5))[int(aMove.w + .5) & 3];
  if (aMove.z > 3.5) { float c = cos(s), d = sin(s); mat2 r = mat2(c, d, -d, c); vec2 o = vec2(aMove.x, 0.); P.xz = r * (P.xz - o) + o; N.xz = r * N.xz; }
  else if (aMove.z < 1.5) {
    float c = cos(s), d = sin(s); mat2 r = mat2(c, d, -d, c);
    if (aMove.z < .5) { P.yz = r * (P.yz - vec2(aMove.y, 0.)) + vec2(aMove.y, 0.); N.yz = r * N.yz; }
    else { P.xy = r * (P.xy - aMove.xy) + aMove.xy; N.xy = r * N.xy; }
  } else {
    if (aMove.z > 2.5) { float t = state(int(aMove.w + 1.5))[int(aMove.w + 1.5) & 3], c = cos(t), d = sin(t); mat2 r = mat2(c, d, -d, c); P.xy = r * (P.xy - aMove.xy) + aMove.xy; N.xy = r * N.xy; }
    P.y += s;
  }
}`;
const STAYS = { aMove: [0, 0, -1, 0] };

const VERT = /* glsl */`${PLACE}
// Bez zmiennych "flat": Chrome z Direct3D 11 gubi przy nich ciecie na karcie.
attribute vec2 aUv; attribute vec4 aTint;
#ifdef MOVING
${MOVE}
#endif
uniform mat4 uInv; uniform int uBase; uniform highp sampler2D uBakeA, uBakeB, uBakeL; uniform float uBakeMix, uBakeK, uLamps; uniform vec3 uAmb;
varying vec3 vP; varying vec3 vN; varying vec2 vUv; varying vec4 vTint; varying vec4 vBake;
varying vec4 vSkin; varying vec3 vEye; varying float vCut;
void main() {
  vec3 P = position, N = normal;
#ifdef MOVING
  move(P, N, -.5);
#endif
  float cut = place(P, N); vCut = cut;
  vP = P; vN = N; vUv = aUv; vTint = vec4(pow(aTint.rgb, vec3(2.2)), aTint.a); vSkin = aSkin;
  int id = uBase + gl_VertexID; ivec2 t = ivec2(id & 2047, id >> 11);
  vec4 lamp = texelFetch(uBakeL, t, 0);
  vBake = vec4(mix(texelFetch(uBakeA, t, 0).rgb, texelFetch(uBakeB, t, 0).rgb, uBakeMix) * uBakeK * uAmb + lamp.rgb * uLamps, lamp.a);
  vEye = (uInv * vec4(cameraPosition, 1.)).xyz;
  vTint.rgb *= mix(1., .58, flown);
#ifdef MOVING
  // Kaseta: zielona jest swieza, brazowa zuzyta, tak jak na schemacie.
  if (aMove.z > 5.5 && aMove.z < 6.5) vTint.rgb = pow(wypalenie(state(int(aMove.w + .5)).w), vec3(2.2)) * vTint.r;
#endif
  gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.);${CLIPPED('P.z', 'cut')}
}`;

const FRAG = /* glsl */`
precision highp sampler2DArray;
uniform sampler2DArray uDetail; uniform vec3 uGlow, uFireC, uFlash; uniform vec4 uFire, uBurn; uniform vec2 uFireIn; uniform float uLamps; uniform sampler2D uMask; uniform vec4 uMaskA; uniform float uMaskZ;
varying vec3 vP; varying vec3 vN; varying vec2 vUv; varying vec4 vTint; varying vec4 vBake;
varying vec4 vSkin; varying vec3 vEye; varying float vCut;
${LIGHT}
${DZIURY}
const float TILE[14] = float[14](96., 72., 46., 120., 150., 90., 110., 190., 90., 60., 80., 48., 60., 700.);
uniform float uUnit, uSea;
vec3 bump(vec3 P, vec3 N, vec2 uv, vec2 g) {
  vec3 p = dFdx(P), q = dFdy(P); vec2 s = dFdx(uv), t = dFdy(uv);
  vec3 a = cross(q, N), b = cross(N, p), T = a * s.x + b * t.x, B = a * s.y + b * t.y;
  float d = max(dot(T, T), dot(B, B));
  return normalize((T * g.x + B * g.y) * (d == 0. ? 0. : inversesqrt(d)) + N);
}
// Czolo ciecia: beton jest jasny i widac w nim kruszywo, metal ma lakier jak w muzealnym przekroju.
vec3 section(int tex, vec3 col) {
  if (tex == 1 || tex == 10 || tex == 11) return vec3(.50, .44, .355);
  if (tex == 2 || tex == 8) return vec3(.42, .34, .20);
  if (tex == 9) return vec3(.16, .17, .19);
  if (tex != 3) return col;
  return vec3(.20, .060, .046);
}
void main() {
  float cut = vCut;
#ifndef CLIPS
  if (vP.z > cut) discard;
#endif
  int tex = int(vSkin.z + .5);
  bool cap = !gl_FrontFacing && cut < 1e5;
  // Bryly zachodza na siebie: przod kolnierza schowany w scianie nie moze psuc jej czola. Obrys mowi, ze w tym miejscu
  // plaszczyzny ciecia jest pelny material, wiec to tez jest czolo.
  if (!cap && abs(cut - uMaskZ) < .5 && vEye.z > cut) {
    vec2 q = vEye.xy + (vP.xy - vEye.xy) * (cut - vEye.z) / min(vP.z - vEye.z, -.001);
    cap = textureLod(uMask, q * uMaskA.xy + uMaskA.zw, 0.).r > .99;
#ifdef OTWORY
    if (cap && dziura(vec3(q, cut))) cap = false;
#endif
  }
#ifdef OTWORY
  if (vSkin.w < 1.5 && dziura(cap ? vEye + (vP - vEye) * (cut - vEye.z) / min(vP.z - vEye.z, -.001) : vP)) discard;
#endif
  vec3 P = vP, N = normalize(vN), col = vTint.rgb, amb = vBake.rgb; vec2 uv = vUv;
  float rough = vSkin.x / 255., metal = vSkin.y / 255., glow = vBake.a;
  if (!gl_FrontFacing) N = -N;
  if (cap) {
    // Oko patrzy przez plaszczyzne ciecia w glab sciany: to, co widac, jest jej wnetrzem, czyli plaskim czolem.
    P = vEye + (vP - vEye) * (cut - vEye.z) / min(vP.z - vEye.z, -.001);
    // Rura w scianie zostaje cala, choc tyl sciany bywa blizej oka niz tyl rury.
    if ((vSkin.w < 1.5 || tex == 1 || tex == 10 || tex == 11) && abs(cut - uMaskZ) < .5 && textureLod(uMask, P.xy * uMaskA.xy + uMaskA.zw, 0.).g > .5) tex = 3;
    N = vec3(0., 0., 1.); uv = P.xy; col = section(tex, col); rough = .62; metal = 0.;
    amb = uFill * .95; glow = 0.;
    if (tex == 0 || tex == 3) tex = 0;
  }
  vec4 d = texture(uDetail, vec3(uv / (TILE[tex] * uUnit * .05), float(tex)));
  // Slady pogody na scianach: zacieki w dol, plamy i brud przy ziemi.
  if (!cap && vSkin.w < .5 && (tex == 1 || tex == 2 || tex == 8)) {
    vec2 q = abs(N.y) < .5 ? vec2(P.x + P.z * .83, P.y) : P.xz; vec3 g = texture(uDetail, vec3(q / vec2(150., abs(N.y) < .5 ? 1500. : 210.), 13.)).rgb;
#ifdef LITE
    float big = g.b;
#else
    float big = texture(uDetail, vec3(q / 900., 13.)).b;
#endif

    float wet = smoothstep(.50, .78, g.g), low = abs(N.y) < .5 ? exp(-max(P.y, 0.) / 26.) : 0.;
    col *= mix(1., .74, wet * .55) * (.82 + .36 * big) * mix(1., .60, low * (.4 + .9 * g.b)); col = mix(col, col * vec3(1.05, .98, .88), wet * .5 + low * .4); rough += .12 * wet;
  }
  float dead = 0.; if (uBurn.w > 0.) { float q = distance(P * vec3(1., .85, 1.), vec3(uBurn.x, uBurn.y * .85, 0.)), n = texture(uDetail, vec3(vec2(P.x + P.z * .7, P.y * .6) / 520., 13.)).r, m = texture(uDetail, vec3(vec2(P.x - P.z, P.y) / 130., 13.)).g; q = uBurn.w * smoothstep(uBurn.z, uBurn.z * .30, q + (n - .5) * uBurn.z * .7); col *= mix(1., .08 + .22 * m, q); rough = mix(rough, .92, q); metal *= 1. - q; amb *= 1. - .72 * q; dead = q; }
  if (!cap) N = bump(P, N, uv, (d.ba - .5) * 2.4);
  // Zgaszona lampa i ciemne okno nie maja wlasnego koloru swiatla.
  // W dzien swiatla w oknie nie widac: zostaje ciemna szyba.
  float on = uLamps * step(dead, .30); bool pane = vTint.a > .25 && vTint.a < .45, sheet = !cap && (pane || vSkin.x < 32. && tex == 0);
  if (!cap && vTint.a > .0 && vTint.a < .92) { if (pane && uEnv.w > .5) on = smoothstep(.55, .95, uLamps); col = pane ? mix(vec3(.010, .015, .020), col, on) : col * mix(.10, 1., on); }
  col *= 2. * d.r; rough = clamp(rough + (d.g - .5) * .9, .08, 1.);
  vec3 V = normalize(vEye - P);
  vec3 o = lit(col, N, V, rough, metal, amb, dot(N, uSun) > 0. ? shade(P, N) : 0.);
  if (sheet) o += room(reflect(-V, N), .02) * (.10 + .5 * pow(1. - max(dot(N, V), 0.), 4.)) * clamp(dot(amb, vec3(1.1)) * 1.4, 0., 1.);
  o += col * (1. - metal * .6) * uGlow * glow + col * uFlash * (.35 + .65 * max(N.y, 0.));
  if (uFire.w > 0.) { vec3 f = uFire.xyz - P; float r = length(f), k = max(1. - r / uFire.w, 0.) * step(length(P.xz - vec2(uFireIn.x, 0.)), uFireIn.y); o += (col + .06 * metal) * uFireC * k * k * (.25 + .75 * max(dot(N, f / max(r, 1.)), 0.)); }
  // Zar grafitu i paliwa nie zalezy od pradu w lampach.
  if (!cap) o += vTint.rgb * vTint.a * 5. * (vTint.a > .92 ? .30 + 1.25 * smoothstep(.36, .66, d.r) : on * on);
  gl_FragColor = vec4(veil(o, distance(vEye, P)), 1.);
  ${FINISH}
}`;

/** Material bryl. `base` to numer pierwszego wierzcholka siatki w teksturze wypieku. */
export function solidMaterial(base = 0, moving = false) {
  return new Shader(cutting({ vertexShader: K ? K.cienie.wierzcholki(VERT) : VERT, fragmentShader: K ? K.cienie.bryla(LIGHT, FINISH, DZIURY) : FRAG, side: THREE.DoubleSide, defines: { ...(moving && { MOVING: 1 }), ...(dziury.sa && { OTWORY }) }, uniforms: { ...shared, ...K?.latarnie, uBase: { value: base } } }));
}

// ---- Cienie i swiatlo rozproszone ------------------------------------------------------------------------------

const DEPTH = { vertex: /* glsl */`${PLACE}${MOVE}
uniform mat4 uView; varying float vOver;
void main() { vec3 P = position, N = normal; move(P, N, 1.5); float cut = place(P, N); vOver = P.z - cut; gl_Position = uView * vec4(P, 1.);${CLIPPED('P.z', 'cut')}
}`, fragment: /* glsl */`
varying float vOver;
void main() {
#ifndef CLIPS
  if (vOver > 0.) discard;
#endif
  gl_FragColor = vec4(1.);
}` };

// Obrys: patrzac prosto w plaszczyzne, tyl bryly dodaje jeden, a przod odejmuje; zostaje liczba bryl w tym punkcie.
// Drugi kanal liczy tak samo sama stal.
const MASK = { vertex: /* glsl */`${PLACE}${MOVE}
uniform vec4 uMaskA; uniform float uMaskZ; varying float vOver; varying float vSteel;
void main() {
  vec3 P = position, N = normal; move(P, N, 1.5); float cut = place(P, N);
  vOver = P.z - cut; vSteel = float(int(aSkin.z + .5) == 3); gl_Position = vec4((P.xy * uMaskA.xy + uMaskA.zw) * 2. - 1., 0., 1.);${CLIPPED('P.z', 'cut')}
  if (abs(cut - uMaskZ) > .5 || aMove.z > 4.5) gl_Position = vec4(2., 2., 2., 1.);
}`, fragment: /* glsl */`
varying float vOver; varying float vSteel;
void main() {
#ifndef CLIPS
  if (vOver > 0.) discard;
#endif
  gl_FragColor = (gl_FrontFacing ? -1. : 1.) * vec4(1., vSteel, 0., 0.);
}` };

const LAMPS = 40;
// Kazdy wierzcholek jest jednym punktem tekstury: ile nieba widzi z danej strony.
const GATHER = { vertex: /* glsl */`${PLACE}${MOVE}
uniform int uBase; uniform vec2 uSize; uniform mat4 uView; varying vec3 vP; varying vec3 vN; varying vec3 vQ;
void main() {
  int id = uBase + gl_VertexID; vec2 t = vec2(float(id & 2047), float(id >> 11));
  vec3 P = position, N = normal; move(P, N, 1.5); place(P, N);
  vN = N; vP = P; vQ = (uView * vec4(P + N * 3., 1.)).xyz * .5 + .5;
  gl_PointSize = 1.; gl_Position = vec4((t + .5) / uSize * 2. - 1., 0., 1.);
}`, fragment: /* glsl */`
uniform highp sampler2D uDepth; uniform vec3 uDir, uSky; uniform vec4 uLamp[${LAMPS}]; uniform vec4 uLampC[${LAMPS}]; uniform int uLampN; uniform bool uFirst; uniform vec4 uCore; uniform vec4 uReach; uniform vec4 uBounce;
varying vec3 vP; varying vec3 vN; varying vec3 vQ;
void main() {
  vec3 N = normalize(vN); vec4 o = vec4(0.);
  if (uLampN < 0) {
    float c = dot(N, uDir);
    if (c > 0.) o.rgb = uSky * c * (any(greaterThan(abs(vQ.xy - .5), vec2(.5))) ? 1. : step(vQ.z - .0016, texture2D(uDepth, vQ.xy).r));
    // Swiatlo odbite od wszystkiego dookola dochodzi z pierwszym kierunkiem.
    if (uFirst) o.rgb += uBounce.w > .5 ? uBounce.rgb * (.35 + .65 * max(-N.y, 0.) + .15 * (1. - abs(N.y))) : vec3(.085, .080, .078) + vec3(.05, .045, .04) * max(-N.y, 0.) + vec3(.045, .055, .07) * max(N.z, 0.);
  } else {
    // Osobno, raz na elektrownie: lampy w srodku budynkow i poswiata rdzenia. Lampy moga zgasnac.
    for (int i = 0; i < uLampN; i++) {
      vec3 d = uLamp[i].xyz - vP; float r = length(d), k = max(1. - r / uLamp[i].w, 0.);
      o.rgb += uLampC[i].rgb * k * k * (.35 + .65 * max(dot(N, d / max(r, 1.)), 0.)) * step(abs(d.x), uLampC[i].w);
    }
    vec3 d = uCore.xyz - vP; d.y *= .55; float r = length(d);
    if (length(vP.xz - uReach.xy) < uReach.z) { float k = max(1. - r / uCore.w, 0.); o.a = k * k * (.25 + .75 * max(dot(N, normalize(d)), 0.)); }
  }
  gl_FragColor = o;
}` };

const target = (w, h, o) => new THREE.WebGLRenderTarget(w, h, { minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter, generateMipmaps: false, ...o });

/** Rysuje do tekstury poza goglami: w sesji XR renderer sam podmienia kamere, a tu nie moze. */
export function offscreen(renderer, to, f) {
  const [xr, was, clear, tone] = [renderer.xr.enabled, renderer.getRenderTarget(), renderer.autoClear, renderer.toneMapping];
  const color = renderer.getClearColor(new THREE.Color()), alpha = renderer.getClearAlpha();
  renderer.xr.enabled = false; renderer.autoClear = false; renderer.toneMapping = THREE.NoToneMapping;
  renderer.setRenderTarget(to);
  f();
  renderer.setRenderTarget(was); renderer.xr.enabled = xr; renderer.autoClear = clear; renderer.toneMapping = tone;
  renderer.setClearColor(color, alpha);
}

/**
 * To, od czego zalezy polozenie i ciecie wierzcholka. Swiatlo ma wlasny wskaznik na ciecia: w spacerze po modelu sciany stoja cale, a cienie i swiatlo
 * zostaja takie, jakie widac z zewnatrz, wiec w srodku jest jasno i niczego nie trzeba liczyc od nowa.
 */
export const fate = { uCut: { value: shared.uCut.value }, uWreck: shared.uWreck, uParts: shared.uParts, uState: shared.uState };

export class Light {
  constructor(renderer) {
    // Barwa tych obrazow jest niepotrzebna, wiec ma jeden bajt na punkt; telefonowi starcza tez krotsza glebokosc.
    const size = Math.min(tier.shadow, renderer.capabilities.maxTextureSize), bits = tier.light ? THREE.UnsignedShortType : THREE.UnsignedIntType, thin = { format: THREE.RedFormat };
    this.renderer = renderer; this.floats = renderer.extensions.has('EXT_color_buffer_float') || renderer.extensions.has('EXT_color_buffer_half_float');
    const depth = new THREE.DepthTexture(size, size, bits);
    depth.compareFunction = THREE.LessEqualCompare; depth.minFilter = depth.magFilter = THREE.LinearFilter;
    this.shadow = target(size, size, { ...thin, depthTexture: depth });
    shared.uShade.value = depth; shared.uTexel.value = 1 / size;
    const far = new THREE.DepthTexture(tier.probe, tier.probe, bits);
    this.probe = target(tier.probe, tier.probe, { ...thin, depthTexture: far });
    this.camera = new THREE.Camera();
    this.uDepthView = { value: new THREE.Matrix4() };
    this.solidDepth = new Shader({ vertexShader: DEPTH.vertex, fragmentShader: DEPTH.fragment, side: THREE.DoubleSide, uniforms: { ...fate, uView: this.uDepthView } });
    const add = { blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor, blendSrcAlpha: THREE.OneFactor, blendDstAlpha: THREE.OneFactor, depthTest: false, depthWrite: false };
    this.tally = new Shader(cutting({ vertexShader: MASK.vertex, fragmentShader: MASK.fragment, side: THREE.DoubleSide, ...add, uniforms: { ...fate, uMaskA: shared.uMaskA, uMaskZ: shared.uMaskZ } }));
    this.settle = new Shader({ vertexShader: 'void main() { gl_Position = vec4(position.xy, 0., 1.); }', fragmentShader: 'uniform sampler2D uCount; void main() { gl_FragColor = vec4(step(vec2(.5), texelFetch(uCount, ivec2(gl_FragCoord.xy), 0).rg), 0., 1.); }', uniforms: { uCount: { value: null } }, depthTest: false, depthWrite: false });
    this.solidDepth.defaultAttributeValues = this.tally.defaultAttributeValues = STAYS;
    const quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), this.settle); quad.frustumCulled = false; this.sheet = new THREE.Scene(); this.sheet.add(quad);
    this.g = { ...fate, uFirst: { value: false }, uSize: { value: new THREE.Vector2() }, uView: this.uDepthView, uDepth: { value: far }, uDir: { value: new THREE.Vector3() }, uSky: { value: new THREE.Color() }, uLamp: { value: [] }, uLampC: { value: [] }, uLampN: { value: -1 }, uCore: { value: new THREE.Vector4() }, uReach: { value: new THREE.Vector4() }, uBounce: { value: new THREE.Vector4() } };
    /** Swiatlo spod golego nieba zamiast z sali; `wide` to obszar mapy cienia, gdy jest wiekszy od makiety. */
    this.open = false; this.wide = null;
    // Kierunki rowno rozlozone po niebie, troche ponizej horyzontu, w kolejnosci, ktora szybko daje rowny obraz.
    this.dirs = [];
    const N = tier.dirs, gcd = (a, b) => b ? gcd(b, a % b) : a, hop = [29, 11, 5].find(s => s % N > 2 && gcd(s, N) === 1) ?? 1;
    for (let i = 0; i < N; i++) { const k = (i * hop) % N, y = 1 - (k + 0.5) / N * 1.12, r = Math.sqrt(Math.max(0, 1 - y * y)), a = k * 2.39996; this.dirs.push(new THREE.Vector3(r * Math.cos(a), y, r * Math.sin(a))); }
    this.todo = 0; this.fade = 0;
  }
  /** Siatki rzucajace cien; `box` obejmuje cala makiete, `lamps` to [[x, y, z, zasieg, [r, g, b], pol szerokosci]]. */
  set(meshes, box, lamps, core, reach, z, draw) {
    // Stare materialy odchodza dopiero po narysowaniu nowych: inaczej karta kompilowalaby ten sam program przy kazdej elektrowni.
    const old = this.points?.children.map(p => p.material); this.dispose();
    this.scene = new THREE.Scene(); this.points = new THREE.Scene();
    let base = 0;
    for (const m of meshes) {
      const d = draw?.(m) ?? new THREE.Mesh(m.geometry); d.material = this.solidDepth; d.frustumCulled = false; clipped(d); if (!m.userData.bezCienia) this.scene.add(d);
      const g = new THREE.BufferGeometry(); for (const k of ['position', 'normal', 'aSkin', 'aPart', 'aMove']) if (m.geometry.attributes[k]) g.setAttribute(k, m.geometry.attributes[k]);
      const p = new THREE.Points(g, new Shader({ vertexShader: GATHER.vertex, fragmentShader: GATHER.fragment, uniforms: { ...this.g, uBase: { value: base } }, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor, blendSrcAlpha: THREE.OneFactor, blendDstAlpha: THREE.OneFactor, depthTest: false, depthWrite: false, transparent: true }));
      p.material.defaultAttributeValues = STAYS; p.frustumCulled = false; this.points.add(p);
      m.material.uniforms.uBase.value = base;
      base += m.geometry.attributes.position.count;
    }
    const h = Math.max(1, Math.ceil(base / 2048));
    const type = this.floats ? THREE.HalfFloatType : THREE.UnsignedByteType; this.bakes = [0, 1].map(() => target(2048, h, { type, depthBuffer: false }));
    this.g.uSize.value.set(2048, h);
    const L = lamps.slice(0, LAMPS);
    this.g.uLamp.value = Array.from({ length: LAMPS }, (_, i) => new THREE.Vector4(...(L[i]?.slice(0, 4) ?? [0, 0, 0, 1])));
    this.g.uLampC.value = Array.from({ length: LAMPS }, (_, i) => new THREE.Vector4(...(L[i]?.[4] ?? [0, 0, 0]), L[i]?.[5] ?? 1e6));
    this.lamps = L.length;
    this.g.uCore.value.set(...core); this.g.uReach.value.set(...reach, 0);
    this.box = box; this.front = 0;
    shared.uBakeA.value = this.bakes[0].texture; shared.uBakeB.value = this.bakes[1].texture; shared.uBakeMix.value = 0;
    this.bulbs = target(2048, h, { type, depthBuffer: false }); shared.uBakeL.value = this.bulbs.texture;
    offscreen(this.renderer, this.bulbs, () => { this.g.uLampN.value = this.lamps; this.renderer.setClearColor(0, 0); this.renderer.clear(); this.renderer.render(this.points, this.camera); });
    old?.forEach(m => m.dispose());
    // Telefon padlby pod wszystkimi kierunkami naraz: zaczyna od kilku, a reszta dochodzi w nastepnych klatkach.
    this.cast(); this.start(); this.first = true; this.run(tier.burst); this.section(z);
  }
  /** Obrys bryl w plaszczyznie `z`; liczy sie raz, gdy ciecie stanie. */
  section(z) {
    if (!this.floats) { shared.uMask.value ??= new THREE.DataTexture(new Uint8Array(4), 1, 1); shared.uMask.value.needsUpdate = true; return; }
    const b = this.box, w = tier.mask, h = Math.min(w, Math.ceil(w * (b.max.y - b.min.y) / (b.max.x - b.min.x)));
    if (this.mask?.height !== h) {
      this.mask?.dispose(); this.count?.dispose();
      const o = { format: THREE.RGFormat, depthBuffer: false };
      this.count = target(w, h, { ...o, type: THREE.HalfFloatType }); this.mask = target(w, h, { ...o, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter });
    }
    const s = [1 / (b.max.x - b.min.x), 1 / (b.max.y - b.min.y)];
    shared.uMaskA.value.set(s[0], s[1], -b.min.x * s[0], -b.min.y * s[1]); shared.uMaskZ.value = z;
    this.scene.overrideMaterial = this.tally;
    offscreen(this.renderer, this.count, () => { this.renderer.setClearColor(0, 0); this.renderer.clear(); this.renderer.render(this.scene, this.camera); });
    this.scene.overrideMaterial = null;
    this.settle.uniforms.uCount.value = this.count.texture;
    offscreen(this.renderer, this.mask, () => this.renderer.render(this.sheet, this.camera)); this.count.dispose();
    shared.uMask.value = this.mask.texture;
  }
  dispose() {
    this.bakes?.forEach(b => b.dispose()); this.bulbs?.dispose(); this.points?.children.forEach(p => { p.geometry.dispose(); });
  }
  /** Macierz: makieta na szescian -1..1 widziana z kierunku `d`. */
  _aim(d, out, box = this.box) {
    const c = box.getCenter(new THREE.Vector3()), up = Math.abs(d.y) > 0.9 ? new THREE.Vector3(1, 0, 0) : new THREE.Vector3(0, 1, 0);
    const view = new THREE.Matrix4().lookAt(d, new THREE.Vector3(), up).setPosition(c).invert();
    const b = new THREE.Box3(), v = new THREE.Vector3(), { min, max } = box;
    for (let i = 0; i < 8; i++) b.expandByPoint(v.set(i & 1 ? max.x : min.x, i & 2 ? max.y : min.y, i & 4 ? max.z : min.z).applyMatrix4(view));
    const s = b.getSize(new THREE.Vector3()).addScalar(8), m = b.getCenter(new THREE.Vector3());
    out.makeScale(2 / s.x, 2 / s.y, -2 / s.z).multiply(new THREE.Matrix4().makeTranslation(-m.x, -m.y, -m.z)).multiply(view);
  }
  /** Mapa cienia lampy nad stolem. */
  cast() {
    this._aim(shared.uSun.value, this.uDepthView.value, (this.open && this.wide) || this.box);
    offscreen(this.renderer, this.shadow, () => { this.renderer.clear(); this.renderer.render(this.scene, this.camera); if (this.open) this.more?.(this.uDepthView.value); });
    shared.uShadeM.value.makeScale(0.5, 0.5, 0.5).setPosition(0.5, 0.5, 0.5).multiply(this.uDepthView.value);
  }
  /** Zaczyna nowy wypiek swiatla rozproszonego; stary widac do konca. */
  start() { this.todo = this.dirs.length; this.rata = 0; }
  _show() { shared.uBakeMix.value = this.front ? this.fade : 1 - this.fade; }
  /** Kilka kierunkow na klatke, a po ostatnim plynne przejscie. */
  run(count, raty = 1) {
    if (!this.todo) return; const r = this.rata ?? 0; this.rata = raty > 1 ? (r + 1) % raty : 0;
    const to = this.bakes[1 - this.front], N = this.dirs.length;
    for (; count > 0 && this.todo > 0; count--, this.todo--) {
      const i = N - this.todo, d = this.dirs[i];
      if (i === 0) offscreen(this.renderer, to, () => { this.renderer.setClearColor(0, 0); this.renderer.clear(); });
      this._aim(d, this.uDepthView.value);
      if (raty === 1 || r < raty - 1) offscreen(this.renderer, this.probe, () => { if (raty === 1 || !r) this.renderer.clear(); const calosc = raty > 1 ? this._czesc(r, raty - 1) : null; this.renderer.render(this.scene, this.camera); calosc?.(); });
      if (raty > 1 && r < raty - 1) return;
      this.g.uDir.value.copy(d); this.g.uFirst.value = this.open || i === 0; this.g.uLampN.value = -1;
      // Niebo sali: chlodne z gory i z przodu, ciepla smuga od strony lampy.
      const sun = Math.max(0, d.dot(shared.uSun.value)), w = 3.4 / N;
      this.g.uSky.value.setRGB((0.34 + 0.40 * sun) * w, (0.42 + 0.34 * sun) * w, (0.56 + 0.22 * sun) * w).multiplyScalar(d.y < 0 ? 0.5 : 1);
      // Pod golym niebem: blekit jasniejszy przy horyzoncie i cieplejszy od strony slonca, a z dolu to, co odda ziemia.
      if (this.open) { const h = 1 - Math.max(0, d.y), k = d.y < 0 ? 0 : (0.60 + 0.5 * h * h + 0.55 * sun ** 3) * 2.25 / N; this.g.uSky.value.setRGB((0.40 + 0.10 * h) * k, (0.47 + 0.08 * h) * k, (0.70 - 0.02 * h) * k); }
      this.g.uBounce.value.set(0.155 / N, 0.145 / N, 0.115 / N, this.open ? 1 : 0);
      offscreen(this.renderer, to, () => this.renderer.render(this.points, this.camera));
    }
    // Swiatlo z polowy kierunkow, wzmocnione dwa razy, wyglada prawie jak cale.
    if (this.todo) { if (this.first) { shared.uBakeMix.value = 1 - this.front; shared.uBakeK.value = N / (N - this.todo); } return; }
    this.front = 1 - this.front; this.fade = this.first ? 1 : 0; this.first = false; shared.uBakeK.value = 1; this._show();
  }
  /** Zostawia w siatkach cienia tylko `k`-ta z `n` czesci zakresow. Zwraca to, co przywraca calosc. */
  _czesc(k, n) {
    const l = this.scene.children.filter(m => m.isBatchedMesh).map(m => { const { _multiDrawStarts: S, _multiDrawCounts: C, _multiDrawCount: N } = m; let suma = 0; for (let i = 0; i < N; i++) suma += C[i]; let a = 0, b = 0, t = 0; for (let i = 0; i < N; i++) { if (t < suma * k / n) a = i + 1; if (t < suma * (k + 1) / n) b = i + 1; t += C[i]; } if (!k) a = 0; m._multiDrawStarts = S.subarray(a, b); m._multiDrawCounts = C.subarray(a, b); m._multiDrawCount = b - a; return () => Object.assign(m, { _multiDrawStarts: S, _multiDrawCounts: C, _multiDrawCount: N }); }); return () => l.forEach(f => f());
  }
  /** `raty`: na ile klatek rozlozyc jeden kierunek; ostatnia zbiera wynik, a poprzednie rysuja po kawalku to, co zaslania. */
  tick(dt, count, raty) {
    if (this.fade < 1) { this.fade = Math.min(1, this.fade + dt * 3); this._show(); } else this.run(count, raty);
  }
}

// ---- Faktury ---------------------------------------------------------------------------------------------------

const PAINT = /* glsl */`
uniform int uLayer; varying vec2 vUv;
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
// Szum, ktory zszywa sie na brzegach: \`n\` oczek na bok.
float noise(vec2 u, vec2 n) {
  vec2 p = u * n, i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  vec2 a = mod(i, n), b = mod(i + 1., n);
  return mix(mix(hash(a), hash(vec2(b.x, a.y)), f.x), mix(hash(vec2(a.x, b.y)), hash(b), f.x), f.y);
}
float fbm(vec2 u, vec2 n) { float s = 0., a = .5; for (int i = 0; i < 5; i++) { s += a * noise(u, n); n *= 2.; a *= .5; } return s / .97; }
float line(float x, float w) { return smoothstep(w, 0., abs(fract(x + .5) - .5)); }
vec2 stones(vec2 u, float n) {
  vec2 p = u * n, i = floor(p), f = fract(p); float d = 9., id = 0.;
  for (int y = -1; y < 2; y++) for (int x = -1; x < 2; x++) {
    vec2 g = vec2(x, y), c = mod(i + g, n); float e = length(g + vec2(hash(c), hash(c + 7.)) * .8 + .1 - f) - .28 * hash(c + 3.);
    if (e < d) { d = e; id = hash(c + 11.); }
  }
  return vec2(d, id);
}
// x: wysokosc, y: jasnosc (1 = bez zmian), z: szorstkosc (0 = bez zmian).
vec3 coat(vec2 u, int k) {
  float a = fbm(u, vec2(4.)), b = fbm(u + .37, vec2(24.)), g = hash(floor(u * 512.));
  if (k == 0) return vec3(0., 1. + (a - .5) * .10, (b - .5) * .15);
  if (k == 1) {
    float j = max(line(u.x * 2., .008), line(u.y * 2., .008)), t = 0.;
    vec2 h = fract(u * 2. + .25) - .5; h = abs(fract(u * 4.) - .5) ; t = smoothstep(.035, .02, length(h));
    float run = fbm(u * vec2(1., 1.), vec2(28., 2.));
    return vec3(b * .5 - j * .9 - t * .7 + g * .08, 1. + (a - .5) * .34 + (run - .5) * .22 + (b - .5) * .16 - j * .22 - t * .25, (a - .5) * .2);
  }
  if (k == 2) {
    float x = fract(u.x * 8.), r = smoothstep(.08, .2, x) * smoothstep(.62, .5, x), s = line(u.y, .012);
    return vec3(r * 2.2 - s * .8, 1. + (a - .5) * .16 - s * .3 - (1. - r) * .10 + (fbm(u, vec2(32., 2.)) - .5) * .12, (b - .5) * .2);
  }
  if (k == 3) return vec3(b * .10, 1. + (a - .5) * .16 + (b - .5) * .08, (a - .5) * .25 + (b - .5) * .15);
  if (k == 4) {
    float c = fbm(u, vec2(60.)), d = fbm(u + .2, vec2(9.));
    return vec3(c * 2.2 + g * .5, .72 + (c - .5) * 1.1 + (d - .5) * .5 + g * .2, .1);
  }
  if (k == 5) return vec3(g * .35 + b * .2, 1. + (a - .5) * .25 + (g - .5) * .25, (b - .5) * .2);
  if (k == 6) {
    vec2 s = stones(u, 14.), t = stones(u + .43, 30.);
    float v = fbm(u, vec2(3., 22.)), p = smoothstep(.02, -.03, s.x) * step(.45, s.y), q = smoothstep(.02, -.04, t.x) * step(.6, t.y);
    return vec3(b * .8 + p * 1.2 + q * .6, .78 + (v - .5) * .9 + (b - .5) * .4 + p * (.55 + s.y * .5) + q * .5, .1);
  }
  if (k == 7) {
    float r = fbm(u, vec2(2., 40.)), f = fbm(u, vec2(4., 160.)), y = u.y * 7. + r * 2.6, q = .5 + .5 * sin(y * 6.283);
    return vec3(f * .12, .86 + (q - .5) * .30 + (f - .5) * .35 + (r - .5) * .3, (f - .5) * .3);
  }
  if (k == 8) { float s = line(u.x * 2., .012); return vec3(g * .3 + b * .4 + s * .5, 1. + (a - .5) * .25 + (g - .5) * .22 - s * .15, .05); }
  if (k == 9) { float j = max(line(u.x * 3., .03), line(u.y * 3., .03)); return vec3(-j * 1.2, 1. - j * .55 + (hash(floor(u * 3.)) - .5) * .22 + (b - .5) * .1, .0); }
  if (k == 10) { float j = max(line(u.x, .006), line(u.y, .006)); return vec3(-j * .4, 1. - j * .3 + (a - .5) * .16 + (b - .5) * .08, (a - .5) * .35); }
  // Pogoda na scianach: dwa rodzaje plam i zacieki.
  if (k == 13) return vec3(0.);
  float row = floor(u.y * 8.), x = u.x * 4. + .5 * mod(row, 2.), j = max(line(x, .035), line(u.y * 8., .06));
  return vec3(-j * 1.4 + b * .3, 1. - j * -.15 + (hash(vec2(mod(floor(x), 4.), row)) - .5) * .4 * (1. - j) + (b - .5) * .2, .0);
}
void main() {
  if (uLayer == 12) { gl_FragColor = vec4(.5); return; }
  if (uLayer == 13) { gl_FragColor = vec4(fbm(vUv, vec2(6.)), fbm(vUv, vec2(34., 5.)) * .75 + fbm(vUv + .31, vec2(9., 4.)) * .35, fbm(vUv + .6, vec2(12.)), fbm(vUv + .13, vec2(48.))); return; }
  float e = 1. / 512.; vec3 c = coat(vUv, uLayer);
  float x = coat(fract(vUv + vec2(e, 0.)), uLayer).x - coat(fract(vUv - vec2(e, 0.)), uLayer).x;
  float y = coat(fract(vUv + vec2(0., e)), uLayer).x - coat(fract(vUv - vec2(0., e)), uLayer).x;
  gl_FragColor = vec4(clamp(c.y * .5, 0., 1.), clamp(.5 + c.z, 0., 1.), clamp(.5 - x * .35, 0., 1.), clamp(.5 - y * .35, 0., 1.));
}`;

const KARTKA = 'varying vec2 vUv; void main() { vUv = uv; gl_Position = vec4(position.xy, 0., 1.); }', malarz = layer => new Shader({ uniforms: { uLayer: layer }, vertexShader: KARTKA, fragmentShader: PAINT, depthTest: false, depthWrite: false });
/**
 * Kompiluje shadery siatek w tle i czeka na nie bez zatrzymywania strony. Rysowanie materialu, ktorego karta jeszcze nie skonczyla, blokuje watek na sekundy:
 * w goglach nie ma wtedy klatek, a przegladarka pisze, ze strona nie odpowiada. Na ekran, do gogli i do tekstury to dla karty dwa rozne programy.
 */
export async function brew(renderer, list, camera, scene, textured = [false, true]) {
  const gl = renderer.getContext(), wait = new Set(), some = { traverse: f => list.forEach(f), traverseVisible() {} }, to = new THREE.WebGLRenderTarget(1, 1, { depthBuffer: false });
  const go = () => { for (const m of renderer.compile(some, camera, scene)) { const p = renderer.properties.get(m).currentProgram; if (p) wait.add(p); } };
  try { for (const t of textured) if (t) offscreen(renderer, to, go); else go(); } finally { to.dispose(); }
  for (const from = performance.now(); performance.now() - from < 30000 && !gl.isContextLost();) { for (const p of wait) if (p.isReady()) wait.delete(p); if (!wait.size) return; await new Promise(f => setTimeout(f, 8)); }
}
/** Shader faktur sklada sie najdluzej ze wszystkich. Zwraca to, co `makeDetail` ma po sobie sprzatnac. */
export async function readyDetail(renderer) { const q = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), malarz({ value: 0 })); await brew(renderer, [q], new THREE.Camera(), new THREE.Scene(), [true]); return () => { q.geometry.dispose(); q.material.dispose(); }; }

/** Zdjecia materialow (`sheets`: numer faktury -> arkusz) zastepuja faktury liczone; arkusz ma cztery pola: jasnosc, chropowatosc i nachylenia. */
export function makeDetail(renderer, sheets) { for (const _ of detale(renderer, sheets)); }
/** To samo po kawalku: po kazdych dwoch fakturach mozna oddac watek przegladarce. */
export function* detale(renderer, sheets = {}) {
  const n = tier.detail, t = new THREE.WebGLArrayRenderTarget(n, n, 14, { depthBuffer: false });
  Object.assign(t.texture, { wrapS: THREE.RepeatWrapping, wrapT: THREE.RepeatWrapping, minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: true, anisotropy: Math.min(tier.light ? 2 : 8, renderer.capabilities.getMaxAnisotropy()) });
  const layer = { value: 0 };
  const m = malarz(layer);
  const photo = new Shader({ uniforms: { uSheet: { value: null }, uEdge: { value: 0 } }, vertexShader: m.vertexShader, fragmentShader: `uniform sampler2D uSheet; uniform float uEdge; varying vec2 vUv;
void main() { vec2 q = clamp(vUv, uEdge, 1. - uEdge) * .5; gl_FragColor = vec4(textureLod(uSheet, q + vec2(0., .5), 0.).r, textureLod(uSheet, q + .5, 0.).r, textureLod(uSheet, q, 0.).r, textureLod(uSheet, q + vec2(.5, 0.), 0.).r); }`, depthTest: false, depthWrite: false });
  const quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), m), camera = new THREE.Camera();
  quad.frustumCulled = false;
  for (let i = 0; i < 14; i++) { if (i && i % 2 === 0) yield; offscreen(renderer, null, () => { const s = sheets[i]; quad.material = s ? photo : m; if (s) { photo.uniforms.uSheet.value = s; photo.uniforms.uEdge.value = 1 / s.image.width; } layer.value = i; renderer.setRenderTarget(t, i); renderer.render(quad, camera); }); }
  // Arkusze sa juz przepisane, wiec na karcie nie musza zostac.
  for (const s of Object.values(sheets)) s?.dispose();
  quad.geometry.dispose(); m.dispose(); photo.dispose();
  shared.uDetail.value = t.texture;
}
