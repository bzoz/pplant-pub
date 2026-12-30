// Ostatnie przebiegi obrazu na komputerze: swiatlo wychodzi poza lampy i okna, a jasne miejsca przechodza lagodnie w biel, tak jak w `src/compose.wgsl`.
// Telefon i gogle rysuja prosto na ekran: tam zostaje samo kolano w shaderze.
import * as THREE from 'three';
import { tier } from '../tier.js';

const KOLANO = 'vec3 kolano(vec3 c) { return mix(.5 + .5 * (1. - exp(-(c - .5) / .5)), c, step(c, vec3(.5))); }';
/** Zwykle shadery wolaja `toneMapping()`: pod nazwa CustomToneMapping three pozwala wstawic wlasny. */
export function ton(renderer) {
  const k = 'tonemapping_pars_fragment'; if (!THREE.ShaderChunk[k].includes('kolano')) THREE.ShaderChunk[k] = THREE.ShaderChunk[k].replace('vec3 CustomToneMapping( vec3 color ) { return color; }', `${KOLANO} vec3 CustomToneMapping( vec3 color ) { return kolano( color * toneMappingExposure ); }`);
  renderer.toneMapping = THREE.CustomToneMapping;
}

const VERT = 'varying vec2 vUv; void main() { vUv = uv; gl_Position = vec4(position.xy, 0., 1.); }';
const przebieg = (fragmentShader, uniforms) => new THREE.ShaderMaterial({ vertexShader: VERT, fragmentShader, uniforms, depthTest: false, depthWrite: false });
let S = null;
function przygotuj(renderer) {
  const v = renderer.getDrawingBufferSize(new THREE.Vector2()); if (S && S.r === renderer && S.w === v.x && S.h === v.y) return S;
  if (S) for (const t of [S.cel, ...S.pol]) t.dispose(); const was = S?.r === renderer ? S : null, w = v.x, h = v.y, o = { type: THREE.HalfFloatType, depthBuffer: false, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter };
  const cel = new THREE.WebGLRenderTarget(w, h, { type: THREE.HalfFloatType, samples: 4, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter }), pol = []; for (let k = 1; k < 6; k++) pol.push(new THREE.WebGLRenderTarget(Math.max(2, w >> k), Math.max(2, h >> k), o));
  if (was) { Object.assign(was, { cel, pol, w, h }); return was; }
  const kadr = new THREE.Mesh(new THREE.PlaneGeometry(2, 2)); kadr.frustumCulled = false; const scena = new THREE.Scene(); scena.add(kadr); const u = { uA: { value: null }, uD: { value: new THREE.Vector2() }, uProg: { value: 0 }, uEks: { value: 1 } };
  const w_dol = przebieg(`uniform sampler2D uA; uniform vec2 uD; uniform float uProg, uEks; varying vec2 vUv; void main() { vec3 c = vec3(0.); for (int i = 0; i < 4; i++) { vec2 e = vec2(i & 1, i >> 1) * 2. - 1.; vec3 q = min(texture2D(uA, vUv + e * uD).rgb * uEks, vec3(12.)); float l = max(mix(dot(q, vec3(.3, .55, .15)), max(q.r, max(q.g, q.b)), .35), 1e-4); c += uProg > 0. ? q * (max(l - uProg, 0.) / l) : q; } gl_FragColor = vec4(c * .25, 1.); }`, u);
  const w_gore = przebieg(`uniform sampler2D uA; uniform vec2 uD; varying vec2 vUv; void main() { vec3 c = texture2D(uA, vUv).rgb * 4.; for (int i = 0; i < 4; i++) { vec2 e = vec2(i & 1, i >> 1) * 2. - 1.; c += texture2D(uA, vUv + e * uD).rgb * 2. + texture2D(uA, vUv + vec2(e.x, 0.) * (i > 1 ? uD : vec2(0.)) + vec2(0., e.y) * (i > 1 ? vec2(0.) : uD)).rgb; } gl_FragColor = vec4(c / 16., 1.); }`, { uA: u.uA, uD: u.uD }); Object.assign(w_gore, { transparent: true, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor });
  const w_koniec = przebieg(`uniform sampler2D uA, uB; uniform float uEks; varying vec2 vUv; ${KOLANO}
void main() { vec3 c = texture2D(uA, vUv).rgb * uEks + texture2D(uB, vUv).rgb * .20; vec2 q = vUv - .5; c *= 1. - dot(q, q) * .55; c = kolano(max(c, 0.)); c = mix(c * 12.92, 1.055 * pow(c, vec3(1. / 2.4)) - .055, step(.0031308, c)); gl_FragColor = vec4(c + (fract(sin(dot(gl_FragCoord.xy, vec2(12.99, 78.23))) * 43758.5) - .5) / 255., 1.); }`, { uA: { value: null }, uB: { value: null }, uEks: u.uEks });
  return S = { r: renderer, cel, pol, w, h, kadr, scena, kamera: new THREE.Camera(), u, w_dol, w_gore, w_koniec };
}
/** Rysuje scene: w goglach wprost, na ekranie przez obraz o pelnej jasnosci. */
export function rysuj(renderer, scene, camera) {
  if (renderer.xr.isPresenting || tier.light || !renderer.extensions.has('EXT_color_buffer_float')) return renderer.render(scene, camera); const s = przygotuj(renderer), eks = renderer.toneMappingExposure, tone = renderer.toneMapping;
  renderer.setRenderTarget(s.cel); renderer.clear(); renderer.render(scene, camera);
  const was = renderer.autoClear; renderer.toneMapping = THREE.NoToneMapping; renderer.autoClear = false; const krok = (m, z, do_) => { s.kadr.material = m; s.u.uA.value = z.texture; renderer.setRenderTarget(do_); renderer.render(s.scena, s.kamera); };
  s.u.uEks.value = eks; s.u.uProg.value = 0.85; let z = s.cel; for (const p of s.pol) { s.u.uD.value.set(0.5 / z.width, 0.5 / z.height).multiplyScalar(2); krok(s.w_dol, z, p); s.u.uProg.value = 0; s.u.uEks.value = 1; z = p; }
  for (let k = s.pol.length - 1; k > 0; k--) { s.u.uD.value.set(1 / s.pol[k].width, 1 / s.pol[k].height); krok(s.w_gore, s.pol[k], s.pol[k - 1]); }
  s.u.uEks.value = eks; s.w_koniec.uniforms.uA.value = s.cel.texture; s.w_koniec.uniforms.uB.value = s.pol[0].texture; s.kadr.material = s.w_koniec; renderer.setRenderTarget(null); renderer.render(s.scena, s.kamera); renderer.autoClear = was; renderer.toneMapping = tone;
}
