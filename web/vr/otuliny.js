// To, po czym w spacerze poznaje sie urzadzenia, choc sa zamkniete: rury w barwie tego, co w nich plynie, ze strzalkami, ktore jada tak szybko jak woda,
// wodowskazy z lustrem z modelu i kontrolki. Barwa bierze sie ze stanu modelu tak samo jak w wodzie i parze na przekroju. Wszystko lezy w siatce pomostow.
import * as THREE from 'three';
import { solidMaterial, STATE } from './look.js';
import { sciete, GROUP as G, TEX, paint } from './solid.js';
import { C } from './parts.js';
import { HEAD } from './fluid.js';
import { BELKA } from './pomosty.js';

const FARBA = paint(0xffffff, { rough: 0.5, tex: TEX.smooth }), SZKLO = paint(0xdfeaf2, { rough: 0.3, tex: TEX.smooth }), OPRAWA = paint(0x2b3743, { rough: 0.5, metal: 0.3 });
/** Bryly z `f` dostaja znacznik `z` = [rodzaj, miejsce w stanie, ...]: dodatni rodzaj to promien rury, -1 wodowskaz, -2 kontrolka, -3 wieszak u kopuly, ktory znika razem z nia. */
export const znak = (b, z, f) => { const a = b.s.n; f(); b.zywe.push([a, b.s.n, z]); };

function rury(b, c) {
  for (const r of c.ribbons) { if (r.group !== G.pipes && !r.coat || r.duct || !(r.len > 0.5)) continue; /* Pompa dostawiona do chlodni ma rure bez dlugosci. */ const R = r.half + (r.coat ? r.coat + 1.4 : 4.4); /* `coat` maja rury wewnatrz bloku RBMK. */ znak(b, [R, r.at, r.phase, r.len], () => b.s.with({ keep: true }, () => b.s.tube(sciete(r.way, R), R, FARBA, { n: 2 * r.half > 29 ? 28 : 18 }))); }
}
/** Rurka ze skala przed zbiornikiem: widac w niej ten sam poziom wody, co na schemacie. */
function wodowskazy(b, c, przod) {
  const { s } = b, v = c.M.find('vessel'), W = v?.inner?.drum; for (const i of [...c.M.items, ...(W ? [{ kind: 'drum', at: v.at, cx: (W.x0 + W.x1) / 2, hw: (W.x1 - W.x0) / 2, R: (W.y1 - W.y0) / 2 }] : [])]) {
    if (!['boiler', 'pressurizer', 'condenser', 'injection', 'drum'].includes(i.kind)) continue; const w = c.waters.find(q => q.at === i.at); if (!w) continue; const kula = !['condenser', 'drum'].includes(i.kind), R = i.R ?? przod(i), dx = kula ? 0.42 * i.hw : 0.2 * i.hw, x = i.cx + dx, z = (kula ? Math.sqrt(Math.max(0, i.hw * i.hw - dx * dx)) : R) + 5, m = 0.1 * (w.y1 - w.y0), y0 = w.y0 + m, y1 = w.y1 - m;
    znak(b, [-1, i.at, 0, 0], () => s.box([x - 1.7, y0, z - 1], [x + 1.7, y1, z + 1], SZKLO)); s.with({ keep: true }, () => { for (const d of [-2.9, 2.1]) s.box([x + d, y0 - 1, z - 1.6], [x + d + 0.8, y1 + 1, z + 1.4], OPRAWA); for (const y of [y0 - 3, y1]) { s.box([x - 3.4, y, z - 2], [x + 3.4, y + 3, z + 2], OPRAWA); s.bar([x, y + 1.5, z - 1], [x, y + 1.5, z - 11], 2.4, BELKA); }
      for (let k = 0; k <= 10; k++) { const y = y0 + (y1 - y0) * k / 10; s.box([x + 2.9, y - 0.25, z + 0.2], [x + (k % 5 ? 4.6 : 6.6), y + 0.25, z + 0.8], C.white); } });
  }
}
/** Skrzynka z kontrolka przy pompach i zaworach: zielona pracuje, zolta czeka, czerwona to awaria. */
function kontrolki(b, c, przod) {
  const { s } = b; for (const i of c.M.items) { if (!['pump', 'valve', 'relief', 'injection'].includes(i.kind)) continue; const x = i.cx, z = przod(i) + 1, y = i.kind === 'injection' ? i.y0 + 0.5 * (i.y1 - i.y0) : i.cy; s.with({ keep: true }, () => { s.box([x - 4, y - 5, z - 4], [x + 4, y + 5, z + 2.4], OPRAWA); znak(b, [-2, i.at, 0, 0], () => s.box([x - 2, y - 2, z + 2.3], [x + 2, y + 2, z + 3.8], SZKLO)); }); }
}
export function zywe(c, b, przod) { b.zywe = []; rury(b, c); wodowskazy(b, c, przod); kontrolki(b, c, przod); }
/** Znaczniki zywych bryl jako cecha wierzcholkow gotowej siatki. */
export function znaczniki(b, g) { const a = new Float32Array(4 * g.attributes.position.count); for (const [p, q, z] of b.zywe) for (let v = p; v < q; v++) a.set(z, 4 * v); g.setAttribute('aZyw', new THREE.BufferAttribute(a, 4)); return g; }

const wstaw = (s, a, b) => { if (!s.includes(a)) throw new Error('otuliny: w shaderze brak ' + a); return s.replace(a, b); };
/** Material bryl, ktory umie tez pokazac rure z plynem, wodowskaz i kontrolke. `telefon`: w low-poly to material z `soft.js`, bo zwykly czyta wypieki, ktorych telefon nie ma. */
export function materialSpaceru(podloga, telefon = null) {
  // Sterowniki Adreno zle czytaja wektor pod numerem ze zmiennej, wiec telefon wybiera liczbe iloczynem.
  const m = telefon ?? solidMaterial(), faza = telefon ? 'dot(state(f), vec4(equal(ivec4(0, 1, 2, 3), ivec4(f & 3))))' : 'state(f)[f & 3]', heat = HEAD.match(/vec3 heat\(float t\) \{[^\n]*\}/)[0]; m.uniforms = { ...m.uniforms, uPodl: { value: podloga } };
  let v = wstaw(m.vertexShader, 'void main() {', `attribute vec4 aZyw; varying vec4 vZyw; uniform float uPodl;${telefon ? '' : ' uniform float uJasno;'}\n#ifndef MOVING\n${STATE}\n#endif\n${heat}\nvoid main() {`);
  v = wstaw(v, 'vTint.rgb *= mix(1., .58, flown);', /* glsl */`vTint.rgb *= mix(1., .58, flown); vZyw = vec4(0.);
  if (aZyw.x > .5) {
    int o = int(aZyw.y + .5), f = int(aZyw.z + .5); vec4 a = state(o), b = state(o + 4), d = state(o + 8); float s = aUv.y, len = aZyw.w, e = clamp(s, .01, len - .01), y = uPodl - P.y;
    bool wet = d.z > .5 && ((e < b.z && y > b.w) || (e > len - d.x && y > d.y)); vec3 para = pow(mix(vec3(.66, .70, .73), vec3(.80, .72, .56), clamp(b.x, 0., 1.)), vec3(2.2));
    vTint.rgb = wet ? heat(mix(a.y, a.z, clamp(s / len, 0., 1.))) : mix(pow(vec3(.36, .41, .46), vec3(2.2)), para, clamp(a.w * 1.3, 0., 1.)); vZyw = vec4(1., s - ${faza}, aUv.x / aZyw.x, a.x);
    if (d.w > 1.5) P = vec3(0., -1e5, 0.);
  } else if (aZyw.x < -2.5) { if (state(16).y > .5) P = vec3(0., -1e5, 0.); }
  else if (aZyw.x < -1.5) { float l = state(int(aZyw.y + .5) + 4).y; vTint = l < .5 ? vec4(.02, .025, .03, 0.) : vec4(l < 1.5 ? vec3(.05, .62, .16) : l < 2.5 ? vec3(.95, .60, .04) : vec3(.90, .05, .03), 1.); }
  else if (aZyw.x < -.5) { vec4 a = state(int(aZyw.y + .5)); vTint.rgb = heat(a.y); vZyw = vec4(2., uPodl - a.x, P.y, 0.); }`); m.vertexShader = v;
  m.fragmentShader = wstaw(wstaw(m.fragmentShader, 'void main() {', 'varying vec4 vZyw;\nvoid main() {'), 'float dead = 0.;', /* glsl */`if (vZyw.x > 1.5) { col = vZyw.z < vZyw.y ? vTint.rgb : vec3(.62, .68, .72); if (abs(vZyw.z - vZyw.y) < .8) col = vec3(.95); }
  else if (vZyw.x > .5) {
    // Strzalki dookola rury: zeby o czubkach w strone przeplywu, zeby bylo je widac z kazdej strony.
    float t = abs(fract(vZyw.z * .63662 + .5) - .5) * 2., k = vZyw.w < 0. ? -1. : 1., q = mod(vZyw.y + k * t * 11., 76.), w = max(fwidth(vZyw.y), .2), l = dot(col, vec3(.3, .6, .1)), a = smoothstep(0., w, q) * smoothstep(8. + w, 8., q) * (abs(vZyw.w) > .5 ? .92 : .30);
    col = mix(col, l > .42 ? vec3(.22, .16, .10) : vec3(.92), a);
  }
  float dead = 0.;`); return m;
}
