// Wyglad wnetrz: faktury w jednej tablicy, swiatlo z map wypieczonych w Blenderze i odbicia z obrazu sali zrobionego raz na karcie.
// Zadna lampa nie jest liczona na zywo: gasnie albo zapala sie cala mapa, wiec sala z tysiacem lamp kosztuje tyle co z jedna.
import * as THREE from 'three';
import { Shader, tier } from '../tier.js';
import { shared as swiat, FINISH, offscreen } from '../look.js';
import { G, KAFEL } from './forma.js';
import { K, skad } from '../styl.js';

const V3 = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z);
const ARKUSZE = ['gladki', 'tynk', '../../swiat/beton', 'plytki', 'zywica', 'ryfel', 'szczotka', 'oslona', 'odlew', 'trapez', 'lino', 'glazura', 'kable', 'krata', 'brud', 'detal'];
// Ile drobnej struktury z arkusza `detal` ma kazda faktura: farba z walka, beton z porami, wypuklosc.
const DETAL = [[.55, 0, .5], [1, .15, 1], [0, 1, .9], [.1, .55, .25], [.15, .8, .6], [.35, .15, .3], [.3, 0, .15], [.5, 0, .35], [.7, .2, .8], [.6, .1, .5], [.25, .5, .5], [.12, 0, .08], [.2, 0, .2], [.3, .2, .2], [0, 0, 0], [0, 0, 0]];

/** Wspolne dla wszystkich sal: stan lamp i pory dnia. `uMoc` to jasnosc tego, co swieci, wedlug `G`. */
export const stan = {
  uFakt: { value: null }, uLampy: { value: new THREE.Color(1, 1, 1) }, uAwaria: { value: new THREE.Color(0, 0, 0) }, uDzien: { value: new THREE.Color(1, 1, 1) }, uBasen: { value: new THREE.Color(0, 0, 0) },
  uMoc: { value: Object.keys(G).map(() => V3(1, 1, 1)) }, uMgla: { value: new THREE.Vector4(0.6, 0.62, 0.64, 0) }, uDym: { value: new THREE.Vector4(20, 0, 0, 0) }, uMokro: { value: 0 }, uSkok: { value: 0 }, uCzas: { value: 0 }, uOgien: { value: new THREE.Vector4(0, 0, 0, 0) }, uOgienC: { value: new THREE.Color(0, 0, 0) }, uWidok: { value: null }, uWid: { value: 0 }, uBurza: { value: new THREE.Vector2() },
};

const obrazek = async (url, max) => { const r = await fetch(url); if (!r.ok) throw Object.assign(new Error(`${url}: ${r.status}`), { net: true }); const b = await r.blob(), o = { colorSpaceConversion: 'none', premultiplyAlpha: 'none', imageOrientation: 'flipY' }; let q = await createImageBitmap(b, o); if (max && q.width > max) { const s = max / q.width, w = max, h = Math.round(q.height * s); q.close(); q = await createImageBitmap(b, { ...o, resizeWidth: w, resizeHeight: h, resizeQuality: 'medium' }); } return q; };
/** Zdjecie na karcie, bez przeliczania barw. */
export async function tekstura(url, { max, mip = false, format = THREE.RGBAFormat } = {}) {
  const t = new THREE.Texture(await obrazek(url, max)); Object.assign(t, { flipY: false, generateMipmaps: mip, minFilter: mip ? THREE.LinearMipmapLinearFilter : THREE.LinearFilter, magFilter: THREE.LinearFilter, format, colorSpace: THREE.NoColorSpace, needsUpdate: true }); t.onUpdate = () => { t.source.data?.close?.(); t.onUpdate = null; }; return t;
}

/** Druga mapa swiatla lezy w pliku jako trzy szare obrazy jeden pod drugim (awaryjne, dzien, basen): tu trafiaja do trzech kanalow. */
export async function zloz(renderer, url, o) {
  const a = await tekstura(url, o), w = a.image.width, h = Math.round(a.image.height / 3), t = new THREE.WebGLRenderTarget(w, h, { depthBuffer: false, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter }), m = new Shader({ uniforms: { uArk: { value: a }, uK: { value: 0.5 / a.image.height } }, vertexShader: 'varying vec2 vUv; void main() { vUv = uv; gl_Position = vec4(position.xy, 0., 1.); }', fragmentShader: `uniform sampler2D uArk; uniform float uK; varying vec2 vUv;
float z(float k) { return textureLod(uArk, vec2(vUv.x, (clamp(vUv.y, 3. * uK, 1. - 3. * uK) + k) / 3.), 0.).r; } void main() { gl_FragColor = vec4(z(0.), z(1.), z(2.), 1.); }`, depthTest: false, depthWrite: false }), q = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), m); q.frustumCulled = false; offscreen(renderer, t, () => renderer.render(q, new THREE.Camera())); a.dispose(); m.dispose(); q.geometry.dispose(); t.texture.dispose = () => t.dispose(); return t.texture;
}

/** Przepisuje arkusze do tablicy faktur. Raz na strone; po utracie karty od nowa. Low-poly czyta z niej sama krate, wiec telefon nie dostaje reszty: prosba o warstwe 13 trafia w jedyna, jaka jest. */
export async function faktury(renderer, tick) {
  if (stan.uFakt.value && stan.uFakt.value.userData.r === renderer) return; const n = tier.detail >= 1024 ? 1024 : 512, lista = K && tier.phone ? ['krata'] : ARKUSZE, N = lista.length, t = new THREE.WebGLArrayRenderTarget(n, n, N, { depthBuffer: false });
  Object.assign(t.texture, { wrapS: THREE.RepeatWrapping, wrapT: THREE.RepeatWrapping, minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter, generateMipmaps: true, anisotropy: Math.min(tier.light ? 2 : 6, renderer.capabilities.getMaxAnisotropy()) });
  const m = new Shader({ uniforms: { uArk: { value: null }, uBrzeg: { value: 0 } }, vertexShader: 'varying vec2 vUv; void main() { vUv = uv; gl_Position = vec4(position.xy, 0., 1.); }', fragmentShader: `uniform sampler2D uArk; uniform float uBrzeg; varying vec2 vUv;
void main() { vec2 q = clamp(vUv, uBrzeg, 1. - uBrzeg) * .5; gl_FragColor = vec4(textureLod(uArk, q + vec2(0., .5), 0.).r, textureLod(uArk, q + .5, 0.).r, textureLod(uArk, q, 0.).r, textureLod(uArk, q + vec2(.5, 0.), 0.).r); }`, depthTest: false, depthWrite: false });
  const quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), m), camera = new THREE.Camera(); quad.frustumCulled = false; let k = 0;
  await Promise.all(lista.map(async (f, i) => { const a = await tekstura(skad(`./faktury/${f}.webp`, import.meta.url), { max: 2 * n }); m.uniforms.uArk.value = a; m.uniforms.uBrzeg.value = 1 / a.image.width; offscreen(renderer, null, () => { renderer.setRenderTarget(t, i); renderer.render(quad, camera); }); a.dispose(); tick?.(++k / N); }));
  quad.geometry.dispose(); m.dispose(); stan.uFakt.value?.dispose(); stan.uFakt.value = t.texture; t.texture.userData.r = renderer;
}

const VERT = /* glsl */`
attribute vec2 aUv, aMapa; attribute vec4 aBarwa, aRodzaj; uniform mat4 uOko; uniform float uCzas, uSkok;
varying vec3 vP, vN, vOko; varying vec2 vUv, vMapa; varying vec4 vBarwa, vRodz;
void main() {
  vec3 P = position, N = normal; vBarwa = vec4(pow(aBarwa.rgb, vec3(2.2)), aBarwa.a);
#ifdef USE_INSTANCING
  P = (instanceMatrix * vec4(P, 1.)).xyz; N = mat3(instanceMatrix) * N;
#endif
#ifdef SKOK
  if (aRodzaj.x > 111.5) P.y += max(0., sin(uCzas * 23. + fract(sin(dot(floor(P.xz * 4.), vec2(12.99, 78.23))) * 43758.5) * 6.28)) * uSkok;
#endif
#ifdef RUCHOME
  vec4 q = modelMatrix * vec4(P, 1.); mat3 m = mat3(modelMatrix); vP = (uOko * q).xyz; vN = mat3(uOko) * (m * N);
#else
  vP = P; vN = N;
#endif
  vUv = aUv; vMapa = aMapa; vRodz = aRodzaj; vOko = (uOko * vec4(cameraPosition, 1.)).xyz; gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.);
}`;

const FRAG = /* glsl */`
precision highp sampler2DArray;
uniform sampler2DArray uFakt; uniform sampler2D uMapa, uMapb; uniform samplerCube uOdbicie; uniform vec4 uZakres; uniform vec3 uMoc[7], uLampy, uAwaria, uDzien, uBasen, uPudA, uPudB, uPudC, uOgienC; uniform vec4 uMgla, uOgien, uDym; uniform vec2 uBurza; uniform float uCzas, uSred, uOdb, uDruga, uWid, uMokro; uniform samplerCube uWidok;
varying vec3 vP, vN, vOko; varying vec2 vUv, vMapa; varying vec4 vBarwa, vRodz;
#ifdef BASEN
uniform vec4 uBrzegi, uLustro, uRdzen;
#endif
#ifdef NAPISY
uniform sampler2D uNapisy;
#endif
const float KAFEL[15] = float[15](${KAFEL.map(v => v.toFixed(2)).join(', ')});
const vec3 DETAL[16] = vec3[16](${DETAL.map(v => `vec3(${v.map(q => q.toFixed(2)).join(', ')})`).join(', ')});
vec3 garb(vec3 P, vec3 N, vec2 uv, vec2 g) {
  vec3 p = dFdx(P), q = dFdy(P); vec2 s = dFdx(uv), t = dFdy(uv); vec3 a = cross(q, N), b = cross(N, p), T = a * s.x + b * t.x, B = a * s.y + b * t.y; float d = max(dot(T, T), dot(B, B));
  return normalize((T * g.x + B * g.y) * (d == 0. ? 0. : inversesqrt(d)) + N);
}
void main() {
  int kod = int(vRodz.x + .5), tex = kod & 15, grupa = kod >> 4; vec3 Ng = normalize(vN), col = vBarwa.rgb, V = vOko - vP; float dal = length(V), drob = 0., rough = vRodz.y / 255., metal = vRodz.z / 255., brud = vRodz.w / 255., kryje = 1.; V /= dal;
  if (!gl_FrontFacing) Ng = -Ng; vec3 N = Ng;
#ifdef NAPISY
  vec4 n = texture2D(uNapisy, vUv); col = n.rgb; kryje = n.a; if (kryje < .02) discard;
#else
  vec4 d = texture(uFakt, vec3(vUv / KAFEL[tex], float(tex)));
  if (tex == 13) {
#ifdef KRATA
    kryje = d.g; d.g = .5;
#endif
  }
  vec3 w = DETAL[tex]; vec4 e1 = vec4(.5); float blisko = mix(2.3, .45, smoothstep(.4, 5., dal)) * smoothstep(15., 10., dal); if (dal < 15.) { e1 = texture(uFakt, vec3(vUv / .5, 15.)); drob = blisko * dot(e1.rg - .5, w.xy); } // Z bliska ostro, z daleka bez powtarzajacego sie wzoru, a jeszcze dalej ziarno jest drobniejsze od punktu obrazu.
#ifndef PROSTE
  if (dal < 30.) { vec4 e2 = texture(uFakt, vec3(mat2(.8, .6, -.6, .8) * vUv / 1.63, 15.)); drob += .45 * smoothstep(30., 20., dal) * dot(e2.rg - .5, w.xy); } // Druga skala lamie powtorzenia.
#endif
  N = garb(vP, Ng, vUv, (d.ba - .5) * 2.4 + (e1.ba - .5) * 2.4 * w.z * min(blisko, 1.4)); col *= 2. * d.r * max(1. + 2. * drob, .25); rough = clamp(rough + (d.g - .5) * .9 - drob * .5, .05, 1.);
#endif
#ifndef PROSTE
  if (brud > .07) { // Zacieki na pionach, kurz na poziomach.
    float pion = 1. - smoothstep(.4, .7, abs(Ng.y)); vec4 b = texture(uFakt, vec3((pion > .5 ? vec2(vP.x + vP.z * .83, vP.y) : vP.xz) / 6., 14.)); float z = smoothstep(.56, .92, mix(b.g, b.r, pion) - 1.1 * drob), k = smoothstep(.35, .8, b.b) * max(Ng.y, 0.); // Brzeg plamy idzie po porach.
    col *= 1. - brud * z * (.27 + .13 * pion); col = mix(col, vec3(.20, .185, .16) * (.6 + b.b), brud * (.07 + .16 * k) * max(Ng.y, 0.)); rough = clamp(rough + brud * (.28 * z + .25 * k + .25 * (b.b - .5)), .05, 1.); metal *= 1. - .6 * brud * z;
  }
#endif
#ifdef SKUTKI
  if (uMokro > 0. && Ng.y > .5) { float k = uMokro * smoothstep(.5, .9, Ng.y); vec2 q = vP.xz * 3.; q += vec2(sin(q.y * 1.7 + uCzas * 2.), sin(q.x * 1.9 - uCzas * 1.7)) * .3; rough = mix(rough, .05, .85 * k); col *= 1. - .38 * k; N = normalize(mix(N, normalize(Ng + vec3(sin(q.x * 5. + uCzas * 6.), 0., sin(q.y * 5.3 - uCzas * 5.3)) * .009), k)); } // Mokra posadzka jest ciemniejsza i blyszczy.
#endif
#ifdef RUCHOME
  vec3 E = textureLod(uOdbicie, N, 6.).rgb * 1.15;
#else
  vec3 a = textureLod(uMapa, vMapa, 0.).rgb; a *= a * uZakres.x; vec3 E = a * uLampy; if (uDruga > 0.) { vec3 b2 = textureLod(uMapb, vMapa, 0.).rgb; b2 *= b2 * uZakres.y;
#ifdef BASEN
    vec2 od = max(uBrzegi.xy - vP.xz, vP.xz - uBrzegi.zw); b2.b *= smoothstep(16., 5., length(max(od, 0.))); // Blask wody nie siega na drugi koniec hali: male platy mapy lapalyby go od sasiadow.
#endif
    E += b2.r * uAwaria + b2.g * uDzien + b2.b * uBasen; }
  // Swiatlo z mapy nie zna nachylenia faktury: przyjmuje sie, ze idzie glownie z gory i troche z boku.
  vec3 dn = N - Ng; E *= clamp(1. + dn.y * .75 + dot(dn, vec3(.38, 0., .55)), .35, 1.7);
#endif
#ifdef SKUTKI
  if (uOgien.w > 0.) { vec3 f = uOgien.xyz - vP; float r = length(f); E += uOgienC * max(1. - r / uOgien.w, 0.) * (.3 + .7 * max(dot(N, f / max(r, .1)), 0.)); }
#endif
  float nv = max(dot(N, V), .02), jas = dot(E, vec3(.3, .5, .2)); vec3 F0 = mix(vec3(.04), col, metal), o = col * (1. - metal) * E;
  // Odbicie sali: promien trafia w jej prostopadloscienny obrys, wiec okna i lampy leza w posadzce tam, gdzie trzeba.
  vec3 R = reflect(-V, N), t = max((uPudA - vP) / R, (uPudB - vP) / R); vec3 D = vP + R * min(min(t.x, t.y), t.z) - uPudC, poza = max(uPudA - vP, vP - uPudB); float obok = smoothstep(0., .6, max(max(poza.x, poza.y), poza.z)); /* poza skrzynia odbicia (pietro nizej) zostaje sam kierunek, mocno rozmyty */ if (obok > 0.) D = R; vec3 S = textureLod(uOdbicie, D, mix(6.5 * sqrt(rough) * smoothstep(0., .25, rough), 6., obok)).rgb;
  vec4 e = rough * vec4(-1., -.0275, -.572, .022) + vec4(1., .0425, 1.04, -.04); vec2 ab = vec2(-1.04, 1.04) * (min(e.x * e.x, exp2(-9.28 * nv)) * e.x + e.y) + e.zw;
#ifdef BASEN
  if (vP.y < uLustro.x) S *= .12;
#endif
  o += S * (F0 * ab.x + ab.y) * uOdb * mix(clamp(jas / uSred * 1.6, .04, 1.), 1., .12);
  if (grupa == 3 && uWid > 0.) { vec3 w = textureLod(uWidok, vec3(V.x, -V.y, V.z), 0.).rgb * (1. + 2.2 * uBurza.y) + vec3(.05, .06, .08) * uBurza.y; if (uBurza.x > 0.) { vec2 q = vec2(abs(N.x) > .5 ? vP.z : vP.x, vP.y); float s = 0.; for (int i = 0; i < 2; i++) { float m = i < 1 ? 17. : 41., k = floor(q.x * m + .3 * sin(q.y * 2.1 + float(i))), a = fract(sin(k * 78.23 + 3.1) * 43758.5), y = fract(q.y * (.30 + .25 * a) + uCzas * (.35 + .9 * a) + a * 7.); s += smoothstep(.5, .1, abs(fract(q.x * m + .3 * sin(q.y * 2.1 + float(i))) - .5)) * smoothstep(.0, .03, y) * smoothstep(.42, .05, y) * step(.45, a); } w *= 1. - .18 * uBurza.x; w += (w * .9 + .012) * s * .45 * uBurza.x; } float F = .04 + .96 * pow(1. - nv, 5.); o = w * (1. - F) * .92 + S * F * uOdb; } // Za szyba prawdziwy swiat: hala stoi do miasta bokiem z oknami.
  else if (grupa < 7) o += vBarwa.rgb * vBarwa.a * 6. * uMoc[grupa];
#ifdef SZKLO
  kryje = clamp(vBarwa.a + .12 + ab.y * 2. + pow(1. - nv, 4.) * .6, 0., 1.); o = S * uOdb * (.05 + pow(1. - nv, 5.)) / max(kryje, .05) + col * E * .5;
#endif
#ifdef BASEN
  if (vP.y < uLustro.x && vP.x > uBrzegi.x && vP.x < uBrzegi.z && vP.z > uBrzegi.y && vP.z < uBrzegi.w) { // Woda polyka czerwien, a przy paliwie swieci na niebiesko.
    float h = uLustro.x - vP.y, l = h / max(abs(V.y), .25) + h * .5; vec2 w = vP.xz * 2.3 + vP.y * .7; float ka = sin(w.x + sin(w.y * 1.3 + uCzas * .7)) + sin(w.y * 1.1 + sin(w.x * .9 - uCzas * .6) * 1.4); o *= 1. + .16 * ka * exp(-h * .35); o = o * exp(-l * vec3(.32, .075, .04)) + (uBasen * vec3(.25, .75, 1.) * .05 + (uLampy * .0065 + uDzien * .003) * vec3(.22, .72, 1.)) * (1. - exp(-l * .22)) * (uLustro.z == 0. ? 1. : .3 + 3.4 * exp(-max(vP.y - uLustro.z, 0.) * .5));
    if (uRdzen.w > 0.) { vec3 c = uRdzen.xyz - vP, q = c - V * max(dot(c, V), 0.); float r2 = uRdzen.w * uRdzen.w, g = r2 / (dot(q, q) + r2); o += uBasen * vec3(.35, .8, 1.) * (1.7 * g * g + .22 * g); } // Blask wokol rdzenia: tym jasniejszy, im blizej niego przechodzi wzrok.
  }
#endif
#ifdef SKUTKI
  if (uMgla.w > 0.) o = mix(uMgla.rgb * (.02 + .85 * uSred * dot(uLampy + uAwaria * .2 + uDzien * .3, vec3(.33))), o, exp(-dal * uMgla.w));
  if (uDym.y > 0.) { float g = max(vOko.y, vP.y), n = min(vOko.y, vP.y), w = clamp((g - uDym.x) / max(g - n, .02), 0., 1.), k = max(g - uDym.x, 0.); o = mix(vec3(.050, .046, .042) * (.25 + .75 * uLampy) + uOgienC * .012, o, exp(-dal * w * uDym.y * (1. - exp(-k * .45)))); } // Czarny dym lezy pod dachem: ginie w nim tylko to, na co patrzy sie przez niego.
#endif
  gl_FragColor = vec4(o, kryje);
  ${FINISH}
}`;

// Mokra posadzka, dym, para i ogien to osobna odmiana kazdego materialu (`SKUTKI`). Sam ich opis w shaderze kosztowal w goglach ponad milisekunde na klatke, takze wtedy, gdy nic sie nie dzialo.
const zywe = new Map(), potrzebne = new WeakMap(), klucze = new Set(); let blizniaki = [], czyje = null, szuka = 0, proba = null;
const trzeba = s => tier.phone || s.uMokro.value > 0 || s.uDym.value.y > 0 || s.uMgla.value.w > 0 || stan.uOgien.value.w > 0;
/** Wlacza odmiane ze skutkami tam, gdzie sa potrzebne. Wylacza ja dopiero po 4 s spokoju, bo kogut mruga. */
export function odmiany() { const t = performance.now(); for (const [m, s] of zywe) { if (trzeba(s)) potrzebne.set(s, t); const v = t - (potrzebne.get(s) ?? -1e9) < 4000; if (v === !!m.defines.SKUTKI) continue; if (v) m.defines.SKUTKI = 1; else delete m.defines.SKUTKI; m.needsUpdate = true; } }
/** Kompiluje w tle to, czego karta jeszcze nie widziala: odmiany ze skutkami oraz ukryty dotad ogien, dym i gruz. Najwyzej jeden nowy program na cwierc sekundy, wiec awaria nie zatrzyma potem obrazu. `sale`: biezaca najpierw. */
export function zawczasu(renderer, sale, scena, kamera, dt) {
  if (tier.phone || (szuka -= dt) > 0) return; szuka = 0.25; if (czyje !== renderer) { czyje = renderer; blizniaki = []; proba = new THREE.WebGLRenderTarget(1, 1, { depthBuffer: false }); klucze.clear(); } const bylo = renderer.info.programs.length;
  const buduj = (q, odbicie) => { const f = () => { renderer.compileAsync({ traverse: f => f(q), traverseVisible() {} }, kamera, scena).catch(e => console.error(e)); }; if (odbicie) offscreen(renderer, proba, f); else f(); }; // Do obrazu i do zdjecia odbic to dla karty dwa rozne programy.
  for (const s of sale) if (s.ready && renderer.info.programs.length === bylo) s.root.traverse(o => {
    const m = o.material; if (!m || Array.isArray(m)) return;
    for (const odbicie of s.odbij ? [false, true] : [false]) if (!zywe.has(m)) { const k = m.uuid + odbicie; if (!klucze.has(k) && renderer.info.programs.length === bylo) { klucze.add(k); buduj(o, odbicie); } } else for (const wiele of m.defines.RUCHOME ? [!!o.isInstancedMesh, !o.isInstancedMesh] : [!!o.isInstancedMesh]) {
      const k = [odbicie, ...Object.keys(m.defines).filter(d => d !== 'SKUTKI').sort(), wiele, !!o.isBatchedMesh, m.side, m.transparent, m.alphaToCoverage, m.fragmentShader !== FRAG].join(); if (klucze.has(k) || renderer.info.programs.length !== bylo) continue; klucze.add(k); const { SKUTKI, ...defines } = m.defines;
      const b = new Shader({ vertexShader: m.vertexShader, fragmentShader: m.fragmentShader, defines: { ...defines, SKUTKI: 1 }, uniforms: m.uniforms, side: m.side, transparent: m.transparent, depthWrite: m.depthWrite }); b.alphaToCoverage = m.alphaToCoverage; blizniaki.push(b);
      buduj(Object.create(o, { material: { value: b }, isInstancedMesh: { value: wiele }, instanceColor: { value: null }, morphTexture: { value: null } }), odbicie);
    }
  });
}
/** Material sali. `rodzaj`: stale, krata, szklo, napisy albo ruchome; `sala` niesie jej mapy, obrys i basen. */
export function material(rodzaj, sala, o = {}) {
  const ruch = rodzaj === 'ruchome', defs = { ...(ruch && { RUCHOME: 1 }), ...(rodzaj === 'krata' && { KRATA: 1 }), ...(rodzaj === 'szklo' && { SZKLO: 1 }), ...(rodzaj === 'napisy' && { NAPISY: 1 }), ...(tier.phone && { PROSTE: 1 }), ...(sala.uBrzegi && !ruch && { BASEN: 1 }), ...o.defines };
  const m = new Shader({ vertexShader: sala.uStyl ? K.sale.vert(VERT) : VERT, fragmentShader: sala.uStyl ? K.sale.frag(FRAG) : FRAG, defines: defs, uniforms: { ...stan, ...sala, ...o.uniforms }, side: rodzaj === 'krata' || rodzaj === 'szklo' ? THREE.DoubleSide : THREE.FrontSide, transparent: rodzaj === 'szklo' || rodzaj === 'napisy', depthWrite: rodzaj !== 'szklo' && rodzaj !== 'napisy' });
  if (trzeba(sala)) m.defines.SKUTKI = 1; zywe.set(m, sala); m.addEventListener('dispose', () => zywe.delete(m)); if (rodzaj === 'krata') m.alphaToCoverage = true; if (rodzaj === 'napisy') Object.assign(m, { polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 }); return m;
}
/** Tafla wody w basenie: odbija sale tym mocniej, im bardziej z ukosa sie patrzy, i lekko faluje. To, co pod nia, barwi `BASEN` powyzej. */
export const woda = sala => new Shader({ uniforms: { ...stan, ...sala }, transparent: true, depthWrite: false, side: THREE.DoubleSide, vertexShader: `uniform mat4 uOko; varying vec3 vP, vOko; void main() { vP = (uOko * modelMatrix * vec4(position, 1.)).xyz; vOko = (uOko * vec4(cameraPosition, 1.)).xyz; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }`, fragmentShader: sala.uStyl ? K.sale.lustro(FINISH) : `uniform samplerCube uOdbicie; uniform vec3 uPudA, uPudB, uPudC, uBasen; uniform float uCzas, uOdb; varying vec3 vP, vOko;
void main() {
  vec3 V = normalize(vOko - vP); vec2 p = vP.xz, g = vec2(0.); float t = uCzas; for (int i = 0; i < 5; i++) { float a = float(i) * 2.4 + .7, k = 1.7 + float(i) * 1.9; vec2 d = vec2(cos(a), sin(a)); g += d * cos(dot(d, p) * k + t * (.5 + .33 * float(i)) + float(i)) * .0075; }
  vec3 N = normalize(vec3(g.x, sign(V.y), g.y)), R = reflect(-V, N), q = max((uPudA - vP) / R, (uPudB - vP) / R), D = vP + R * min(min(q.x, q.y), q.z) - uPudC; float F = .02 + .98 * pow(1. - max(abs(dot(N, V)), .02), 5.);
  vec3 S = textureLod(uOdbicie, D, .6).rgb * uOdb; gl_FragColor = vec4(S + uBasen * .01, F);
  ${FINISH}
}` });
/** Czy druga mapa swiatla (awaryjne, dzien, basen) cokolwiek teraz daje: bez okien i basenu w zwyklej pracy mozna jej nie czytac. */
export const druga = swieci => { const a = stan.uAwaria.value, d = stan.uDzien.value, b = stan.uBasen.value; return a.r + a.g > 1e-4 || swieci.has(G.dzien) && d.g > 1e-4 || swieci.has(G.basen) && b.b > 1e-4 ? 1 : 0; };
/** Ostrosc faktur pod katem. W goglach punkty obrazu sa tak geste, ze polowa wystarcza, a karta oszczedza na tym co osma milisekunde. */
export function ukos(renderer, vr) {
  const t = stan.uFakt.value, n = Math.min(tier.light ? 2 : vr ? 3 : 6, renderer.capabilities.getMaxAnisotropy()); if (!t || t.userData.ukos === n) return; const g = renderer.getContext(), e = g.getExtension('EXT_texture_filter_anisotropic'), w = renderer.properties.get(t).__webglTexture; if (!e || !w) return; t.userData.ukos = n; renderer.state.bindTexture(g.TEXTURE_2D_ARRAY, w); g.texParameterf(g.TEXTURE_2D_ARRAY, e.TEXTURE_MAX_ANISOTROPY_EXT, n);
}
/** Wartosci jednej sali: mapy swiatla, obrys do odbic i srednia jasnosc. */
export const sala = o => ({ uMokro: { value: 0 }, uDym: { value: new THREE.Vector4(o.pud[1][1], 0, 0, 0) }, uMgla: { value: new THREE.Vector4(0.6, 0.62, 0.64, 0) }, uMapa: { value: o.a ?? null }, uMapb: { value: o.b ?? null }, uZakres: { value: new THREE.Vector4(...(o.zakres ?? [4, 4]), 0, 0) }, uOdbicie: { value: null }, uPudA: { value: V3(...o.pud[0]) }, uPudB: { value: V3(...o.pud[1]) }, uPudC: { value: V3(...o.srodek) }, uSred: { value: o.sred ?? 0.5 }, uOdb: { value: 1 }, uDruga: { value: 1 }, ...(o.basen && { uBrzegi: { value: new THREE.Vector4(o.basen.brzegi[0] - 0.03, o.basen.brzegi[1] - 0.03, o.basen.brzegi[2] + 0.03, o.basen.brzegi[3] + 0.03) }, uLustro: { value: new THREE.Vector4(o.basen.y, 1, o.basen.zar ?? 0, 0) }, uRdzen: { value: new THREE.Vector4(...(o.basen.rdzen ?? [0, 0, 0, 0])) } }) });
export { swiat };
