// To, co widac w glab przez drzwi i szyby, za ktorymi nie ma sali: kawalek swiata za wyjsciem na teren i kabina operatora za szyba hali RBMK.
// Kazde jest jednym prostokatem, a glebie liczy promien w shaderze, wiec nic nie kosztuje i nie zmienia wypieku.
import * as THREE from 'three';
import { Shader } from '../tier.js';
import { FINISH } from '../look.js';
import { stan } from './wyglad.js';

const VERT = 'varying vec3 vQ, vE; uniform mat4 uTam; void main() { vQ = position; vE = (uTam * vec4(cameraPosition, 1.)).xyz; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }';
/** Swiat za progiem: to samo zdjecie okolicy, ktore widac przez okna hali turbin, obrocone tak, zeby z tylu elektrowni (`uStrona` 1) na wprost bylo miasto, a z przodu (-1) to, co przed nia. */
const SWIAT = /* glsl */`uniform samplerCube uWidok; uniform float uWid, uStrona; varying vec3 vQ, vE; void main() { vec3 d = normalize(vQ - vE), c = uWid > 0. ? textureLod(uWidok, vec3(d.x * uStrona, d.y + .06, d.z * uStrona), 0.).rgb : vec3(.10, .12, .15); gl_FragColor = vec4(c, 1.); ${FINISH} }`;
/** Kabina: skrzynia 4,1 na 1,3 na 2,4 m za szyba. Sufit ze swietlowkami, sciana z szafami i zegarami, pulpit z lampkami. */
const KABINA = /* glsl */`uniform vec3 uLampy, uAwaria; varying vec3 vQ, vE;
float pud(vec2 p, vec2 a, vec2 b) { vec2 q = step(a, p) * step(p, b); return q.x * q.y; }
void main() {
  vec3 d = normalize(vQ - vE), P = vQ; const vec3 A = vec3(-2.2, -1.35, -2.4), B = vec3(2.2, 1.05, 0.); vec3 t = max((A - P) / d, (B - P) / d); float s = min(min(t.x, t.y), t.z); P += d * s; vec3 c; float gora = smoothstep(-1.4, 1.1, P.y);
  if (t.y <= s) c = d.y > 0. ? mix(vec3(.42), vec3(2.6, 2.5, 2.2), pud(vec2(abs(P.x), P.z), vec2(.35, -1.5), vec2(1.65, -1.2))) : vec3(.10, .085, .07);
  else if (t.x <= s) c = vec3(.33, .36, .32) * (.55 + .45 * gora);
  else { // Tylna sciana: szafy z drzwiami, tablica z zegarami, zegar scienny.
    c = vec3(.40, .42, .37) * (.6 + .4 * gora); float k = P.x / .62, r = fract(k), w = pud(P.xy, vec2(-2.05, -1.35), vec2(.45, .62)); c = mix(c, vec3(.50, .53, .50) * (.7 + .3 * gora) * (1. - .75 * step(r, .025)), w); vec2 g = vec2(fract(k) - .5, (P.y - .32) / .62); float R = length(g * vec2(1., 1.)) ; c = mix(c, mix(vec3(.85), vec3(.05), step(.21, R)), w * step(R, .24) * step(1., mod(floor(k) + 8., 2.)));
    c = mix(c, vec3(1.3, .55, .10) * .8, w * pud(vec2(r, P.y), vec2(.42, -.12), vec2(.58, -.06))); vec2 h = P.xy - vec2(1.25, .55); float H = length(h); c = mix(c, vec3(.9), step(H, .17)); c = mix(c, vec3(.03), step(.155, H) * step(H, .18)); c = mix(c, vec3(.03), step(H, .13) * (step(abs(h.x), .008) * step(0., h.y) + step(abs(h.y - h.x * .5), .009) * step(0., h.x)));
  }
  // Pulpit przy szybie i oparcia dwoch foteli stoja przed tylna sciana.
  float q = (-.55 - vQ.y) / d.y; vec3 D = vQ + d * q; if (d.y < 0. && q > 0. && q < s && D.z > -.75) { c = vec3(.36, .39, .37); vec2 n = vec2(fract(D.x * 9.) - .5, fract(D.z * 9.) - .5); float i = floor(D.x * 9.) + 7. * floor(D.z * 9.); c = mix(c, i - 3. * floor(i / 3.) < 1. ? vec3(.2, 1.1, .3) : vec3(1.2, .75, .3), step(length(n), .22) * step(.4, fract(sin(i * 12.9) * 437.5)) * step(-.62, D.z)); }
  else { float f = (-1.15 - vQ.z) / d.z; vec3 F = vQ + d * f; vec2 o = vec2(abs(F.x + .1) - .85, F.y + .62); if (f < s && length(max(abs(o) - vec2(.17, .26), 0.)) < .07) c = vec3(.045, .05, .06); }
  vec3 V = -d; float fr = .04 + .96 * pow(1. - max(V.z, 0.), 5.); gl_FragColor = vec4(c * (uLampy * .62 + uAwaria * .10) * (1. - fr), 1.); ${FINISH}
}`;

const plansza = (w, h, frag) => { const m = new THREE.Mesh(new THREE.PlaneGeometry(w, h), new Shader({ vertexShader: VERT, fragmentShader: frag, uniforms: { ...stan, uTam: { value: new THREE.Matrix4() } } })); m.frustumCulled = false; m.onBeforeRender = () => m.material.uniforms.uTam.value.copy(m.matrixWorld).invert(); return m; };
export const swiat = (w, h) => { const m = plansza(w, h, SWIAT); m.material.uniforms.uStrona = { value: 1 }; return m; };
export const kabina = (w, h) => plansza(w, h, KABINA);
