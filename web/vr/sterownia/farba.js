// Materialy sterowni. Swiatlo jest policzone wczesniej (tools/sterownia) i lezy na dwoch mapach: glownej i awaryjnej,
// a odbicia bierze sie z obrazu sali na szescianie. Nie ma tu zadnego swiatla liczonego na biezaco.

import { K } from '../styl.js';

/** Ile przyrzadow moze podawac liczby: `sig(k)` w shaderze czyta k-ta. */
export const SIGNALS = 1024;
/** Najjasniejsze swiatlo, jakie miesci sie w bajcie mapy i odbicia; te same liczby sa w COMMON i w tools/sterownia. */
export const TOP = { lamp: 4, room: 16 };

const COMMON = /* glsl */`
uniform sampler2D uLm, uLs; uniform vec3 uMain, uSpare, uDim; uniform float uGain;
// Zgaszone lampy nie kosztuja: warunek na liczbie wspolnej dla calego obrazu karta rozstrzyga raz.
vec3 lamps(vec2 l) { vec3 o = uDim; if (uMain.x > 0.) { vec3 a = textureLod(uLm, l, 0.).rgb; o += a * a * 4. * uMain; } if (uSpare.x > 0.) { vec3 b = textureLod(uLs, l, 0.).rgb; o += b * b * 4. * uSpare; } return o; }
#ifndef LITE
uniform samplerCube uEnvA, uEnvB; uniform vec3 uBoxA, uBoxB, uEye;
/** Odbicie: promien trafia w sciane pudla, a obraz jest zrobiony ze srodka sali. */
vec3 room(vec3 P, vec3 R, float rough) {
  vec3 a = (uBoxA - P) / R, b = (uBoxB - P) / R, m = max(a, b); vec3 d = P + R * max(min(min(m.x, m.y), m.z), 0.) - uEye; float l = 6. * sqrt(rough);
  vec3 o = uDim * .5; if (uMain.x > 0.) { vec3 u = textureLod(uEnvA, d, l).rgb; o += u * u * 16. * uMain; } if (uSpare.x > 0.) { vec3 v = textureLod(uEnvB, d, l).rgb; o += v * v * 16. * uSpare; } return o;
}
#endif
vec3 gloss(vec3 P, vec3 V, vec3 N, vec3 F0, float rough, vec3 L) {
#ifdef LITE
  return vec3(0.);
#else
  float nv = max(dot(N, V), .02); vec4 e = rough * vec4(-1., -.0275, -.572, .022) + vec4(1., .0425, 1.04, -.04); vec2 ab = vec2(-1.04, 1.04) * (min(e.x * e.x, exp2(-9.28 * nv)) * e.x + e.y) + e.zw;
  // Tam, gdzie nie dochodzi swiatlo, nie ma tez czego odbijac.
  float open = clamp(dot(L, vec3(.9)) / max(dot(uMain + uSpare, vec3(.06)), .02), 0., 1.); // Matowa farba odbija juz tylko ogolna jasnosc miejsca; obraz sali jest na to za drobny.
  float mat = smoothstep(.40, .62, rough); vec3 S = L * .55; if (mat < 1.) S = mix(room(P, reflect(-V, N), rough), S, mat); return S * (F0 * ab.x + ab.y) * mix(.12, 1., open);
#endif
}
/** Waska krawedz albo cienka rura miesci w jednym punkcie wiele kierunkow, wiec odbija jak matowa i nie iskrzy. */
float blunt(vec3 n, float rough) { vec3 a = dFdx(n), b = dFdy(n); return min(1., sqrt(rough * rough + min(.6, 3. * (dot(a, a) + dot(b, b))))); }
vec3 lin(vec3 c) { return c * (c * (c * .305306011 + .682171111) + .012522878); }`;
const SIG = /* glsl */`uniform highp sampler2D uSig; float sig(float k) { int i = int(k + .5); return texelFetch(uSig, ivec2(i & 63, i >> 6), 0).r; }`;
const FINISH = /* glsl */`
#include <tonemapping_fragment>
#include <colorspace_fragment>`;
const EYE = /* glsl */`uniform mat4 uInv; varying vec3 vP, vV; void look(vec3 p) { vP = p; vV = (uInv * vec4(cameraPosition, 1.)).xyz - p; gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 1.); }`;

/** Sciany, pulpity, meble: jedna siatka. */
const ROOM = { vertex: /* glsl */`
attribute vec4 aCoat, aKind; attribute vec2 aLight; varying vec2 vUv, vL; varying vec3 vN; varying vec4 vC; flat varying vec4 vK; ${EYE}
void main() { vUv = uv; vL = aLight; vN = normal; vC = aCoat; vK = aKind; look(position); }`, fragment: /* glsl */`
uniform mediump sampler2DArray uSkin; uniform float uMean[10]; varying vec2 vUv, vL; varying vec3 vN, vP, vV; varying vec4 vC; flat varying vec4 vK; ${COMMON}
void main() {
  int k = int(vK.x + .5); vec3 t = texture(uSkin, vec3(vUv, vK.x)).rgb, col = lin(vC.rgb) * t / uMean[k], N = normalize(vN), V = normalize(vV); float glow = floor(vK.w / 16. + .01), metal = vK.y / 255., rough = vC.a;
#ifndef LITE
  // Wypuklosc faktury z jej wlasnej jasnosci, bez osobnego obrazka; z daleka zanika i zamienia sie w szorstkosc, zeby nie iskrzyla.
  float w = length(fwidth(vUv)) * 512., fine = 1. / (1. + w * w * 1.6), h = dot(t, vec3(.3333)) * vK.z / 255. * .0011 * fine; vec3 px = dFdx(vP), py = dFdy(vP), r1 = cross(py, N), r2 = cross(N, px); float d = dot(px, r1); vec3 g = sign(d) * (dFdx(h) * r1 + dFdy(h) * r2); N = normalize(abs(d) * N - g * 1.6); rough = clamp(rough * (1.25 - .3 * mix(1., t.g / uMean[k], fine)) + .10 * vK.z / 255. * (1. - fine), .05, 1.);
#endif
  rough = blunt(vN, rough);
  if (glow > .5) { gl_FragColor = vec4(lin(vC.rgb) * t * (glow < 1.5 ? uMain * 2.4 + .02 : glow < 2.5 ? uSpare * 3.5 + .05 : vec3(1.6)) * uGain + (glow < 2.5 && glow > 1.5 ? lin(vC.rgb) * lamps(vL) * .8 * uGain : vec3(0.)), 1.); }
  else { vec3 L = lamps(vL); gl_FragColor = vec4((col * (1. - metal) * L + gloss(vP, V, N, mix(vec3(.04), col, metal), rough, L)) * uGain, 1.); }${FINISH}
}` };

/** Przyrzady: jedna siatka na rodzaj, powtorzona dla kazdej sztuki. Wskazowka, suwak, klawisz i lampka ruszaja sie w shaderze ze stanu sali. */
const FLEET = { vertex: /* glsl */`
attribute vec4 aCoat, aKind, iTurn, iSig, iTint; attribute vec3 iAt, iSize; attribute vec2 iLm;
uniform vec4 uMove; varying vec3 vN, vT, vZ; varying vec4 vC; varying vec2 vUv, vL; flat varying vec4 vK; ${EYE} ${SIG}
vec3 spin(vec3 v, vec4 q) { return v + 2. * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
void main() {
  float role = mod(aKind.w, 16.), own = floor(aKind.w / 16. + .01); vec3 p = position * iSize, n = normal / iSize; float t = clamp((sig(iSig.x) - iSig.y) / (iSig.z - iSig.y), uMove.w, 1.);
  if (role == 1.) { float a = mix(uMove.x, uMove.y, t), c = cos(a), s = sin(a); mat2 r = mat2(c, s, -s, c); p.xy = r * p.xy; n.xy = r * n.xy; }
  if (role == 2.) p.x += mix(uMove.x, uMove.y, t) * iSize.x;
  if (role == 4. || role == 6.) p.z -= uMove.z * sig(iSig.w);
  vC = vec4(role == 3. || role == 6. || own == 1. ? iTint.rgb : aCoat.rgb, aCoat.a); vK = vec4(role, aKind.y / 255., aKind.z / 255., role == 3. || role == 6. ? t : 0.); vT = iTint.rgb; vUv = uv; vL = iLm; vZ = spin(vec3(0., 0., 1.), iTurn); vN = spin(normalize(n), iTurn); look(iAt + spin(p, iTurn));
}`, fragment: /* glsl */`
uniform sampler2D uDial; varying vec3 vN, vP, vV, vT, vZ; varying vec4 vC; varying vec2 vUv, vL; flat varying vec4 vK; ${COMMON}
void main() {
  vec3 N = normalize(vN), V = normalize(vV), Z = normalize(vZ), col = lin(vC.rgb), L = lamps(vL); float metal = vK.y, rough = blunt(vN, vC.a);
  if (vK.x == 5.) col = texture2D(uDial, vUv).rgb;
  // Bok przyrzadu dostaje mniej swiatla niz plyta, na ktorej siedzi, a strona od lamp wiecej.
  vec3 A = L * clamp(.62 + .38 * dot(N, Z) + .30 * (N.y - Z.y), .15, 1.4);
  vec3 o = col * (1. - metal) * A + gloss(vP, V, N, mix(vec3(.04), col, metal), rough, L);
  if (vK.x == 3. || vK.x == 6.) { float f = max(dot(N, V), 0.); o = mix(vec3(dot(col, vec3(.3, .6, .1))), col, .62) * A * .42 + gloss(vP, V, N, vec3(.04), vC.a, L) + (lin(vT) * (1. + 1.2 * f) + vec3(.07) * f * f) * vK.w * 1.2 / max(uGain, .6); }
  // Szybka nad tarcza: samo odbicie, bez rysowania przezroczystosci.
  if (vK.z > .5) o += gloss(vP, V, Z, vec3(.04), .04, L);
#ifdef GLASS
  gl_FragColor = vec4((gloss(vP, V, N, vec3(.05), .10, L) + col * A * 1.5) * uGain, .38 + .45 * pow(1. - abs(dot(N, V)), 2.));
#else
  gl_FragColor = vec4(o * uGain, 1.);
#endif${FINISH}
}` };

/** Pismo i kreski. */
const INK = { vertex: /* glsl */`attribute vec4 aCoat; attribute vec2 aLight; varying vec2 vUv, vL; varying vec4 vC; ${EYE} void main() { vUv = uv; vL = aLight; vC = aCoat; look(position); }`, fragment: /* glsl */`
uniform sampler2D uSheet; varying vec2 vUv, vL; varying vec4 vC; varying vec3 vP, vV; ${COMMON}
void main() {
  float d = texture2D(uSheet, vUv).r, w = clamp(fwidth(d) * .75, .02, .5), a = smoothstep(.5 - w, .5 + w, d); if (a < .01) discard;
  gl_FragColor = vec4(lin(vC.rgb) * (lamps(vL) + vC.a * 2.) * uGain, a);${FINISH}
}` };

/** Miekki cien pod przyrzadem, tam gdzie styka sie z plyta. */
const SHADE = { vertex: /* glsl */`attribute vec4 iTurn, iBox; attribute vec3 iAt; varying vec2 vQ; varying vec4 vB; ${EYE}
vec3 spin(vec3 v, vec4 q) { return v + 2. * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
void main() { vec2 h = iBox.xy + iBox.w; vQ = position.xy * h; vB = iBox; look(iAt + spin(vec3(vQ, 0.), iTurn)); }`, fragment: /* glsl */`
varying vec2 vQ; varying vec4 vB; varying vec3 vP, vV;
void main() { vec2 q = abs(vQ) - vB.xy + vB.z; float d = length(max(q, 0.)) + min(max(q.x, q.y), 0.) - vB.z; float a = smoothstep(vB.w, -vB.w * .35, d); gl_FragColor = vec4(0., 0., 0., .62 * a * a); }` };

/** Cyfry siedmiosegmentowe: kazda cyfra sama czyta swoja liczbe. `iSig`: numer, dzielnik, ile miejsc przed nia ma stac puste, czy jest kropka. */
const DIGIT = { vertex: /* glsl */`attribute vec4 iTurn, iSig, iTint; attribute vec3 iAt; attribute vec2 iSize; varying vec2 vQ; varying vec3 vC; flat varying ivec2 vD; varying float vOn; ${EYE} ${SIG} uniform float uPower;
vec3 spin(vec3 v, vec4 q) { return v + 2. * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
void main() {
  float s = sig(iSig.x), v = floor(abs(s) / iSig.y + (iSig.y < .5 ? .001 : .0005)); int d = int(mod(v, 10.)); bool blank = v < .5 && iSig.z > .5; vD = ivec2(blank ? 0 : (int[10](63, 6, 91, 79, 102, 109, 125, 7, 127, 111))[d], int(iSig.w + .5)); vOn = uPower; vC = iTint.rgb;
  vQ = position.xy * vec2(.62, 1.1); look(iAt + spin(vec3(position.xy * iSize * vec2(.62, 1.1), 0.), iTurn));
}`, fragment: /* glsl */`
varying vec2 vQ; varying vec3 vC, vP, vV; flat varying ivec2 vD; varying float vOn; uniform float uGain;
float bar(vec2 p, vec2 a, vec2 b) { vec2 d = b - a, q = p - a; float t = clamp(dot(q, d) / dot(d, d), 0., 1.); return length(q - d * t); }
void main() {
  vec2 p = vQ; p.x -= p.y * .09; float w = max(fwidth(p.y), .004), on = 0., off = 0.; const float X = .200, Y = .42, G = .05;
  float d[7]; d[0] = bar(p, vec2(-X + G, Y * 2. - Y), vec2(X - G, Y)); d[1] = bar(p, vec2(X, Y - G), vec2(X, G)); d[2] = bar(p, vec2(X, -G), vec2(X, -Y + G)); d[3] = bar(p, vec2(-X + G, -Y), vec2(X - G, -Y)); d[4] = bar(p, vec2(-X, -G), vec2(-X, -Y + G)); d[5] = bar(p, vec2(-X, Y - G), vec2(-X, G)); d[6] = bar(p, vec2(-X + G, 0.), vec2(X - G, 0.));
  for (int k = 0; k < 7; k++) { float a = smoothstep(.046 + w, .046 - w, d[k]); if ((vD.x >> k & 1) == 1) on = max(on, a + .30 * exp(-d[k] * 20.)); else off = max(off, a); }
  if (vD.y == 1) on = max(on, smoothstep(.055 + w, .055 - w, length(p - vec2(.285, -.43))));
  gl_FragColor = vec4(vC * vC * (on * 2.6 * vOn / max(uGain, .7) + off * .012) * uGain, max(on * vOn, off * .5));${FINISH}
}` };

/** Tasma rejestratora: papier przesuwa sie z czasem modelu, a pisak zostawia slad z zapisanej historii. */
const PAPER = { vertex: /* glsl */`attribute vec4 iTurn, iTint; attribute vec3 iAt, iSig; attribute vec2 iSize, iLm; varying vec2 vQ, vL, vS; flat varying vec3 vR; varying vec3 vC; ${EYE}
vec3 spin(vec3 v, vec4 q) { return v + 2. * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
void main() { vQ = position.xy + .5; vS = iSize; vR = iSig; vL = iLm; vC = iTint.rgb; look(iAt + spin(vec3(position.xy * iSize, 0.), iTurn)); }`, fragment: /* glsl */`
uniform highp sampler2D uPast; uniform vec3 uTape; varying vec2 vQ, vL, vS; flat varying vec3 vR; varying vec3 vC, vP, vV; ${COMMON}
// uTape: numer najnowszej probki, ile papieru wysunelo sie od niej, ile probek na calej tasmie.
float past(float k) { int n = 256, i = int(uTape.x) - int(k); i = ((i % n) + n) % n; return (texelFetch(uPast, ivec2(i, int(vR.x + .5)), 0).r - vR.y) / (vR.z - vR.y); }
float mark(float x, float w) { return smoothstep(w, 0., abs(x)); }
void main() {
  vec2 px = vec2(fwidth(vQ.x), fwidth(vQ.y)); float down = (1. - vQ.y) * uTape.z + uTape.y - 1., k = floor(down), f = down - k;
  vec3 c = vec3(.80, .78, .69); float g = max(mark(fract(vQ.x * 10. + .5) - .5, .06 + px.x * 10.), .8 * mark(fract((vQ.y * uTape.z - uTape.y - uTape.x) / 8. + .5) - .5, .05 + px.y * uTape.z / 8.)) * smoothstep(.09, .02, px.x); c = mix(c, vec3(.50, .60, .52), .55 * g);
  if (down >= 0.) { float a = past(k), b = past(k + 1.), v = clamp(mix(a, b, f), .015, .985), s = (b - a) * uTape.z * vS.x / vS.y; float d = abs(vQ.x - v) * vS.x / sqrt(1. + s * s); float w = max(fwidth(vQ.x) * vS.x, .00025); c = mix(c, vC, smoothstep(w + .00045, .0002, d) * .92); }
  vec3 L = lamps(vL), V = normalize(vV), N = normalize(cross(dFdx(vP), dFdy(vP))); gl_FragColor = vec4((c * L * .85 + gloss(vP, V, N, vec3(.04), .04, L)) * uGain, 1.);${FINISH}
}` };

/** Mapa kanalow RBMK: kazda plytka swieci tak, jak grzeje jej miejsce w rdzeniu. */
const CARD = { vertex: /* glsl */`attribute vec2 aLight; varying vec2 vUv, vL; ${EYE} void main() { vUv = uv; vL = aLight; look(position); }`, fragment: /* glsl */`
uniform sampler2D uCells; uniform vec4 uCore; uniform float uPower; varying vec2 vUv, vL; varying vec3 vP, vV; ${COMMON} ${SIG}
// uCore: pierwszy numer kolumn rdzenia w stanie, ile kolumn, ile plytek w poprzek, blysk.
float heat(vec2 c) { float r = length(c), w = r < 1e-3 ? .5 : .5 + .5 * c.x / r, n = uCore.y, h = (n - 1.) * .5, a = h - r * h, b = h + r * h; float A = mix(sig(uCore.x + floor(a)), sig(uCore.x + min(floor(a) + 1., n - 1.)), fract(a)), B = mix(sig(uCore.x + floor(b)), sig(uCore.x + min(floor(b) + 1., n - 1.)), fract(b)); return mix(A, B, w); }
void main() {
  vec2 q = vUv * uCore.z, i = floor(q), f = fract(q) - .5; vec4 t = texelFetch(uCells, ivec2(i), 0); vec3 L = lamps(vL), V = normalize(vV), N = normalize(cross(dFdx(vP), dFdy(vP))), col = vec3(.17, .18, .165); vec3 o;
  float w = fwidth(q.x), far = smoothstep(.25, .9, w); vec2 e = abs(f); float d = max(e.x, e.y), in0 = smoothstep(.43 + w * .5, .43 - w * .5, d);
  if (t.a > .5) {
    vec2 c = (i + .5) / uCore.z * 2. - 1.; float h = heat(c / .985), melt = step(h, -.5); h = max(h, 0.); vec3 k = t.rgb * t.rgb;
    // Skosne brzegi plytki, blysk na gornej krawedzi, a w srodku zarowka.
    float bevel = smoothstep(.31, .43, d), up = f.y > e.x ? 1.3 : f.y < -e.x ? .55 : .85; vec3 face = k * .62 * mix(1., up, bevel);
    float lamp = exp(-dot(f, f) * 5.5) * 1.25 + .28, p = uPower * h; vec3 hot = mix(k, vec3(1., .20, .06), smoothstep(1.08, 1.5, h)); vec3 lit = hot * lamp * p * 1.15;
    if (melt > .5) lit = vec3(1.4, .06, .02) * lamp * uCore.w * uPower;
    o = mix(col * .35 * L, face * L + lit / max(uGain, .6), mix(in0, .74, far)); o += gloss(vP, V, N, vec3(.04), .18, L) * in0;
  } else o = (vec3(.30, .32, .29) + .02 * step(.47, d)) * L + gloss(vP, V, N, vec3(.04), .4, L);
  gl_FragColor = vec4(o * uGain, 1.);${FINISH}
}` };

/** Ekrany: kazdy to warstwa jednej tablicy obrazow. */
const SCREEN = { vertex: /* glsl */`attribute float aPage; varying vec2 vUv; varying float vPage; ${EYE} void main() { vUv = uv; vPage = aPage; look(position); }`, fragment: /* glsl */`
uniform mediump sampler2DArray uPages; uniform float uPower, uTube; varying vec2 vUv; varying float vPage; varying vec3 vP, vV; ${COMMON}
void main() {
  vec2 u = vUv; vec3 c = texture(uPages, vec3(u, vPage)).rgb; if (uTube < .5) c = lin(c) * 1.7; c *= uPower;
  if (uTube > .5) { c *= .82 + .18 * sin(u.y * 1500.) * smoothstep(.0022, .0007, fwidth(u.y)); vec2 v = u * (1. - u); c *= smoothstep(0., .02, v.x * v.y * 4.); }
  vec3 N = normalize(cross(dFdx(vP), dFdy(vP))), V = normalize(vV); vec3 L = uMain * .02 + uSpare * .02; gl_FragColor = vec4((c * (uTube > .5 ? 1.5 : 1.0) / max(uGain, .8) + vec3(.012) * L * 8. + gloss(vP, V, N, vec3(.04), uTube > .5 ? .06 : .32, L) * (uTube > .5 ? 1. : .5)) * uGain, 1.);${FINISH}
}` };

/** Ramka wokol tego, na co wskazuje promien. */
const HALO = { vertex: /* glsl */`uniform vec2 uSize; varying vec2 vQ; ${EYE} void main() { vQ = position.xy * (uSize + .012); look(vec3(0.)); gl_Position = projectionMatrix * modelViewMatrix * vec4(vQ, 0., 1.); }`, fragment: /* glsl */`
uniform vec2 uSize; uniform vec3 uTone; uniform float uBeat; varying vec2 vQ; varying vec3 vP, vV; void main() { vec2 q = abs(vQ) - uSize * .5 - .001; float d = length(max(q, 0.)) + min(max(q.x, q.y), 0.); float w = max(fwidth(d), .0004), a = smoothstep(.0016 + w, .0016, abs(d - .0016)) + .30 * exp(-max(d, 0.) * 500.) * step(0., d); if (a < .01) discard; gl_FragColor = vec4(uTone, a * uBeat);${FINISH} }` };
/** Obwodki wokol wszystkiego, co dziala: jedna siatka, a z daleka kreska ma zawsze choc dwa punkty obrazu. */
const WORKS = { vertex: /* glsl */`attribute vec4 iTurn; attribute vec3 iAt; attribute vec2 iSize; varying vec2 vQ; flat varying vec2 vS; ${EYE}
vec3 spin(vec3 v, vec4 q) { return v + 2. * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
void main() { float far = distance((uInv * vec4(cameraPosition, 1.)).xyz, iAt); vS = iSize * .5 + .004; vQ = position.xy * 2. * (vS + .010 + far * .008); look(iAt + spin(vec3(vQ, 0.), iTurn)); }`, fragment: /* glsl */`
uniform float uShow; varying vec2 vQ; flat varying vec2 vS; varying vec3 vP, vV; void main() { vec2 q = abs(vQ) - vS + .003; float d = length(max(q, 0.)) + min(max(q.x, q.y), 0.) - .003, w = max(fwidth(d), .0003), a = smoothstep(max(.0016, w) + w, max(.0016, w), abs(d)) + .22 * exp(-max(d, 0.) * 260.) * step(0., d); a *= uShow; if (a < .01) discard; gl_FragColor = vec4(1., .66, .10, a);${FINISH} }` };
const NOTE = { vertex: /* glsl */`varying vec2 vUv; void main() { vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }`, fragment: /* glsl */`uniform sampler2D uMap; varying vec2 vUv; void main() { gl_FragColor = texture2D(uMap, vUv); gl_FragColor.rgb /= max(gl_FragColor.a, .01); if (gl_FragColor.a < .01) discard; }` };

export class Paints {
  constructor(THREE, lite) {
    this.THREE = THREE; this.lite = lite; const V = (...a) => new THREE.Vector3(...a), dot = new THREE.DataTexture(new Uint8Array([128, 128, 128, 255]), 1, 1), black = new THREE.DataTexture(new Uint8Array([0, 0, 0, 255]), 1, 1); dot.needsUpdate = black.needsUpdate = true; this.blank = dot;
    this.sig = new Float32Array(SIGNALS); this.sigMap = new THREE.DataTexture(this.sig, 64, SIGNALS / 64, THREE.RedFormat, THREE.FloatType); this.sigMap.needsUpdate = true;
    const cube = () => { const t = new THREE.CubeTexture(Array.from({ length: 6 }, () => { const d = new THREE.DataTexture(new Uint8Array([60, 60, 60, 255]), 1, 1); return d; })); t.needsUpdate = true; return t; };
    this.u = {
      uLm: { value: dot }, uLs: { value: dot }, uMain: { value: V(1, 1, 1) }, uSpare: { value: V(0, 0, 0) }, uDim: { value: V(0.004, 0.005, 0.007) }, uGain: { value: 1 }, uInv: { value: new THREE.Matrix4() }, uEnvA: { value: cube() }, uEnvB: { value: cube() }, uBoxA: { value: V(-6, 0, -9) }, uBoxB: { value: V(6, 3.3, 0) }, uEye: { value: V(0, 1.6, -4) },
      uSkin: { value: null }, uMean: { value: [0.605, 1, 1, 1, 0.70, 0.51, 0.27, 0.51, 0.60, 0.575] }, uSig: { value: this.sigMap }, uSheet: { value: null }, uDial: { value: dot }, uPast: { value: null }, uTape: { value: V(0, 0, 100) }, uPower: { value: 1 },
    };
  }
  make(shader, more = {}, o = {}) { const { THREE } = this; return new THREE.ShaderMaterial({ vertexShader: shader.vertex, fragmentShader: shader.fragment, uniforms: { ...this.u, ...more }, defines: this.lite ? { LITE: 1 } : {}, ...o }); }
  room() { return this.make(K ? K.sterownia.sala(ROOM) : ROOM); }
  fleet(move, glass) { const m = this.make(K ? K.sterownia.przyrzady(FLEET) : FLEET, { uMove: { value: new this.THREE.Vector4(...move) } }, glass ? { transparent: true, depthWrite: false } : {}); if (glass) m.defines.GLASS = 1; return m; }
  ink() { return this.make(INK, {}, { transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -2 }); }
  shade() { return this.make(SHADE, {}, { transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1 }); }
  digit() { return this.make(DIGIT, {}, { transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -2 }); }
  paper() { return this.make(PAPER); }
  card(cells, core) { return this.make(CARD, { uCells: { value: cells }, uCore: { value: new this.THREE.Vector4(...core) } }); }
  screen(pages, tube) { return this.make(SCREEN, { uPages: { value: pages }, uTube: { value: tube ? 1 : 0 } }); }
  halo() { return this.make(HALO, { uSize: { value: new this.THREE.Vector2(0.1, 0.1) }, uTone: { value: new this.THREE.Color(1, 0.75, 0.12) }, uBeat: { value: 1 } }, { transparent: true, depthWrite: false, depthTest: false }); }
  works() { return this.make(WORKS, { uShow: { value: 0 } }, { transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -6 }); }
  note(map) { return this.make(K ? K.sterownia.dymek(NOTE) : NOTE, { uMap: { value: map } }, { transparent: true, depthTest: false, depthWrite: false }); }
}
