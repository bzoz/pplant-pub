// Wejscie do chlodni kominowej. Na dworze stoja schody, mostek i sluza w podstawie, a w srodku ta sama chlodnia rosnie do prawdziwej wysokosci: na rysunku jest
// wielokrotnie mniejsza od hali, zeby sie na nim zmiescila. Miary wnetrza sa wiec w prawdziwych jednostkach, a `wSkali` zapisuje je w ukladzie rysunku.
import * as THREE from 'three';
import { FINISH } from './look.js';
import { HEAD, own, makePlume } from './fluid.js';
import { Shader, tier } from './tier.js';
import { random } from './site.js';
import { TAU, paint } from './solid.js';
import { C } from './parts.js';
import { GR, BELKA } from './pomosty.js';

/** Ile metrow ma w srodku chlodnia, ktora na rysunku ma pelna wysokosc. */
const WYSOKA = 90;
const SKRZYDLO = paint(0x2f6f9f, { rough: 0.45, metal: 0.2 }), SZYBKA = paint(0xbfe6ff, { rough: 0.2, glow: 0.05 });

/** Miary chlodni z jej bryly (`tower` w parts.js): promien plaszcza na wysokosci `v` od gory, brzeg basenu, lustro wody i rury zraszajace. */
function miary(c, i) {
  const W = i.hw, H = i.y1 - i.y0, R = v => (W - 8) * (0.62 + 0.38 * ((v - 0.32) / 0.68) ** 2), brzeg = i.y0 + 0.0672 * H + 8, rury = i.sockets[0] ? i.sockets[0].at[1] : i.y0 + H * 0.55;
  return { i, W, H, R, q: WYSOKA * c.M.unit / H, brzeg, woda: brzeg - 2, rury, dol: i.y0 + 0.16 * H, wnetrze: R(0.84) - 11 };
}
/** Stalowe drzwi z oscieznica i lampa; widac je od strony `k` (+1 to z rosnace). */
function drzwi(s, x, y, z, k, w = 26) {
  const B = (x0, x1, y0, y1, a, b, f) => s.box([x + x0, y + y0, z + Math.min(k * a, k * b)], [x + x1, y + y1, z + Math.max(k * a, k * b)], f), h = w / 2;
  B(-h, h, 0, 44, -1, 1.6, SKRZYDLO); for (const d of [-1, 1]) B(Math.min(d * h, d * (h + 3)), Math.max(d * h, d * (h + 3)), 0, 47, -1, 3.4, C.frame); B(-h - 3, h + 3, 44, 47, -1, 3.4, C.frame); B(-h + 5, h - 5, 27, 38, 1.6, 2.2, SZYBKA); B(h - 6, h - 3, 18, 21, 1.6, 4, C.steel); B(-6, 6, 62, 66, 0, 6, C.dark); B(-5, 5, 60, 62, 0, 5, C.lit);
}

/** Schody, mostek i sluza na dworze oraz pomost nad basenem w srodku. */
export function chlodnia(b, c) {
  const i = c.M.find('tower'); if (!i) return; const m = miary(c, i), { W, q } = m, cx = i.cx, { s } = b, g = c.hill, stopa = g ? g.z1 + g.sl : W + 40, Y = m.brzeg + 2, zp = W + 26, POL = 16;
  // Skarpa jest za stroma, zeby na nia wejsc: gracz odbija sie od jej podnoza, a na gore prowadza schody.
  if (g) b.mur(g.x0 - (g.right ? 0 : g.sl - 3), g.x1 + (g.right ? g.sl - 3 : 0), -20, g.top, g.z0 - g.sl + 3, stopa - 3);
  const grunt = z => !g ? 0 : z <= g.z1 ? g.top : Math.max(0, g.top * (stopa - z) / g.sl), k = b.klatka({ x: cx - POL, kier: 1, z1: stopa + 62, poziomy: [0, Y], dno: 0 }), zt = k.z0;
  b.pomost([{ x0: cx - POL, x1: cx + POL, z0: zp - 2, z1: zt }], Y, { belka: 8 }); for (const d of [-1, 1]) b.barierka(Y, [[cx + d * (POL - 1), zp], [cx + d * (POL - 1), zt]]);
  { const n = Math.max(2, Math.ceil((zt - zp) / 60)); for (let j = 0; j <= n; j++) { const z = zp + 6 + (zt - zp - 10) * j / n; for (const d of [-1, 1]) b.slup(cx + d * (POL - 4), z, grunt(z) - 6, Y - GR, 3); } }
  // Sluza: betonowa kostka w podstawie, od basenu az za jego brzeg.
  const zs = m.wnetrze - 3, ks = POL + 1, top = Math.max(Y + 68, m.dol + 6); s.box([cx - ks, i.y0 + 5, zs], [cx + ks, Y + 78 / q, W - 7], C.concrete, { step: 30 }); s.box([cx - ks - 1.5, Y + 78 / q, zs - 1.5], [cx + ks + 1.5, Y + 84 / q, W - 7], C.dark); s.box([cx - ks, Y - 3, W - 7], [cx + ks, top, zp], C.concrete, { step: 30 }); s.box([cx - ks - 2, top, W - 20], [cx + ks + 2, top + 3, zp + 5], C.dark); b.mur(cx - ks, cx + ks, Y - 3, top, zs, zp);
  drzwi(s, cx, Y, zp, 1); b.tablica('Chłodnia', cx, Y + 53.5, zp + 1.6, { w: 30, h: 7, styl: 'drzwi' }); s.box([cx - POL - 3, 55, k.z1 + 6], [cx + POL + 3, 69, k.z1 + 7.6], BELKA); b.tablica('Wejście do chłodni', cx, 62, k.z1 + 8, { w: 36, h: 9, styl: 'drzwi' });
  b.wejscia.push({ x: cx, y: Y, z: zp, dz: -1, do: ['teren', 'prog-chlodni'] });
  b.miejsce('chlodnia', 'Wejście do chłodni', 'Chłodnia', cx - 78, 0, k.z1 + 120, { yaw: -0.42, pitch: 0.34 }); b.miejsce('mostek', 'Wejście do chłodni', 'Chłodnia', cx, Y, zp + 36, { yaw: Math.PI, ukryte: 1 });
  b.strefy.unshift({ kolo: { x: cx, r: W }, y0: m.woda, y1: i.y1, cale: 1, jasno: 1.5, skala: q, sala: 'chlodnia', nazwa: 'Chłodnia' });

  // W srodku: 20 jednostek to metr.
  b.wSkali(q, () => {
    const X = cx * q, rim = m.brzeg * q, F = rim + 10, dno = (i.y0 + 9) * q, z1 = zs * q, w = 24, Rr = 9 * q, R = 107, za = Math.sqrt((R - 3) ** 2 - (w - 1) ** 2), kolo = { x: X, r: R }, poza = { x: X, r: Rr + 3 };
    b.pomost([{ x0: X - R, x1: X + R, z0: -R, z1: R }], F, { kolo, poza, belka: 9 }); b.pomost([{ x0: X - w, x1: X + w, z0: za, z1 }], F, { belka: 9 }); for (const d of [-1, 1]) b.barierka(F, [[X + d * (w - 1), za], [X + d * (w - 1), z1]]);
    { const a0 = Math.acos((w - 1) / (R - 3)), n = 26, l = []; for (let j = 0; j <= n; j++) { const a = a0 - (Math.PI + 2 * a0) * j / n; l.push([X + (R - 3) * Math.cos(a), (R - 3) * Math.sin(a)]); } b.barierka(F, l); }
    // Slupy stoja na dnie basenu; przez wode widac, dokad siegaja.
    for (let j = 0; j < 8; j++) { const a = TAU * (j + 0.5) / 8; b.slup(X + 88 * Math.cos(a), 88 * Math.sin(a), dno, F - GR, 5); } for (let z = z1 - 24; z > R + 20; z -= 74) for (const d of [-17, 17]) b.slup(X + d, z, dno, F - GR, 4);
    b.mury.push({ x: X, z: 0, r: Rr + 2, y0: dno, y1: m.rury * q }); b.mur(X - ks * q, X + ks * q, dno, F + 200, z1, z1 + 20);
    // Kolnierze pionowej rury, ktora ciepla woda idzie do zraszaczy, i lampy przy pomoscie.
    for (let y = F + 70; y < m.rury * q - 60; y += 190) { s.cyl([X, y, 0], [X, y + 5, 0], Rr + 9, C.steel, { n: 20 }); s.cyl([X, y + 5.6, 0], [X, y + 10.6, 0], Rr + 9, C.steel, { n: 20 }); }
    const lampa = (x, z, dx, dz) => { s.bar([x, F, z], [x, F + 62, z], 2, C.frame); s.bar([x, F + 62, z], [x + dx, F + 64, z + dz], 1.8, C.frame); s.box([x + dx - 4, F + 60, z + dz - 4], [x + dx + 4, F + 63, z + dz + 4], C.lit); }; s.with({ keep: true }, () => { for (let z = z1 - 112; z > R + 10; z -= 96) lampa(X + w - 2, z, -7, 0); for (const a of [0.15, 1.15, 1.85, 2.85]) lampa(X + (R - 4) * Math.cos(-a), (R - 4) * Math.sin(-a), -7 * Math.cos(-a), -7 * Math.sin(-a)); });
    drzwi(s, X, F, z1, -1); b.tablica('Wyjście z chłodni', X, F + 53.5, z1 - 1.6, { yaw: Math.PI, w: 48, h: 8, styl: 'drzwi' }); b.wejscia.push({ x: X, y: F, z: z1, dz: 1, pol: 20, do: ['teren', 'mostek'] });
    { const a = 2.35, x = X + (R - 1) * Math.cos(a), z = (R - 1) * Math.sin(a); for (const d of [-18, 18]) s.box([x + d - 1, F, z - 1.4], [x + d + 1, F + 40, z + 0.4], BELKA); s.box([x - 22.8, F + 21.4, z - 0.4], [x + 22.8, F + 40.6, z + 0.6], C.dark); b.pulpity.push({ id: i.id, nazwa: i.name, x, y: F + 31, z: z + 1, w: 44, h: 17.5 }); }
    b.miejsce('wchlodni', 'W chłodni', 'Chłodnia', X + 88, F, -34, { yaw: 0.5, pitch: 1.12 }); b.miejsce('prog-chlodni', 'W chłodni', 'Chłodnia', X, F, z1 - 40, { pitch: 0.24, ukryte: 1 });
  });
  b.chlodnia = { ...m, x: cx, pomost: 24 / q + 0.6, wejscie: zs, kolo: 107 / q + 0.6 };
}

/**
 * Deszcz wokol gracza, dalekie smugi wody w calym kominie, kregi na lustrze i para, ktora unosi sie ku niebu. Woda pada, dopoki plynie przez zraszacze,
 * a para jest tylko wtedy, gdy chlodnia oddaje cieplo.
 */
export function wnetrzeChlodni(c, m) {
  const g = new THREE.InstancedBufferGeometry(), r = random(29), a = [], ile = tier.light ? [520, 420, 90] : [1500, 1000, 240]; g.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0]), 3)); g.setIndex([0, 1, 2, 0, 2, 3]);
  ile.forEach((n, k) => { for (let j = 0; j < n; j++) a.push(r(), r(), r(), k + 0.98 * r()); }); g.setAttribute('aA', new THREE.InstancedBufferAttribute(new Float32Array(a), 4)); g.instanceCount = a.length / 4;
  const V = (...v) => new THREE.Vector4(...v), mat = new Shader({ transparent: true, depthWrite: false, side: THREE.DoubleSide, uniforms: own({ uM: { value: V(m.x, m.woda, m.rury - 6, 20 / m.q) }, uP: { value: V(m.pomost, m.wejscie, m.kolo, 0) }, uK: { value: V(m.wnetrze - 3, m.R(1 - (m.rury - m.i.y0) / m.H) - 14, 9.5, 0) } }), vertexShader: /* glsl */`
attribute vec4 aA; ${HEAD} uniform vec4 uM, uP, uK; varying float vA, vK, vT; varying vec2 vQ;
// \`uM.w\` to jeden metr. Pod rurami pada wszedzie oprocz pomostu; ku dolowi woda rozchodzi sie az do plaszcza.
float pada(vec2 p, float y) { float h = clamp((y - uM.y) / (uM.z - uM.y), 0., 1.), d = length(p); return step(d, mix(uK.x, uK.y, h)) * step(uK.z, d) * step(uP.z, d) * (abs(p.x) < uP.x && p.y > 0. ? 0. : 1.); }
void main() {
  vec3 eye = (uInv * vec4(cameraPosition, 1.)).xyz, C, P; eye.x -= uM.x; float me = uM.w, on = step(.01, state(12).w), k = floor(aA.w), e = fract(aA.w), a; vQ = position.xy; vK = k; vT = 0.;
  if (k < .5) {
    vec3 B = vec3(15., 11., 15.) * me; float v = (7.5 + 3. * e) * me; C = (fract(vec3(aA.x, aA.z, aA.y) - (eye + vec3(0., v * uTime, 0.)) / B) - .5) * B + eye;
    vec3 f = eye - C; float d = length(f.xz) / me; vec3 x = normalize(vec3(f.z, 0., -f.x)); a = .62 * smoothstep(.5, 1.6, d) * smoothstep(7.4, 5., d) * step(uM.y, C.y) * step(C.y, uM.z);
    P = C + x * position.x * me * max(.006, d * .0013) + vec3(0., position.y * me * (.20 + .16 * e), 0.);
  } else if (k < 1.5) {
    float t = fract(aA.z + uTime * (.16 + .05 * e)), y = mix(uM.z, uM.y, t * (.5 + .5 * t)), q = 6.2832 * aA.x, R = mix(uK.y, uK.x, (uM.z - y) / (uM.z - uM.y)) * sqrt(mix(.03, 1., aA.y)); C = vec3(cos(q) * R, y, sin(q) * R);
    vec3 f = eye - C; float d = length(f.xz) / me; vec3 x = normalize(vec3(f.z, 0., -f.x)); a = .40 * smoothstep(0., .05, t) * smoothstep(3.5, 7., d);
    P = C + x * position.x * me * max(.014, d * .0016) + vec3(0., position.y * me * (.7 + 1.6 * t), 0.);
  } else {
    float w = uTime * (1.1 + .5 * e) + aA.z, n = floor(w), t = w - n; vec2 B = vec2(17.) * me; C = vec3(0., uM.y + .02 * me, 0.); C.xz = (fract(aA.xy + fract(n * vec2(.7549, .5698)) - eye.xz / B) - .5) * B + eye.xz;
    float d = distance(C, eye) / me; P = C + vec3(position.x, 0., position.y) * me * (.05 + .30 * t); a = (1. - t) * .55 * smoothstep(9., 6., d); vT = t;
  }
  a *= on * pada(C.xz, C.y); vA = a; P.x += uM.x; gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.); if (a < .01) gl_Position = vec4(2., 2., 2., 1.);
}`, fragmentShader: /* glsl */`
precision highp float; uniform vec3 uAir; varying float vA, vK, vT; varying vec2 vQ;
void main() {
  float a; if (vK > 1.5) { float d = length(vQ); a = smoothstep(1., .92, d) * smoothstep(.55, .80, d); } else a = step(abs(vQ.x), min((1. - vQ.y) * .62, (1. + vQ.y) * 2.6));
  if (a * vA < .01) discard; gl_FragColor = vec4(mix(vec3(.42, .68, .95), vec3(.80, .92, 1.), vK > 1.5 ? .6 : .35) * uAir, a * vA); ${FINISH}
}` });
  const deszcz = new THREE.Mesh(g, mat); deszcz.renderOrder = 3;
  // Kleby zaczynaja sie wysoko nad glowa i kurcza sie ku gorze, wiec nie zaslaniaja kregu nieba.
  const y = f => f.toFixed(1), para = makePlume(c, { miekka: true, ile: tier.light ? 22 : 34, tempo: 0.03, daleko: '(.25 + .65 * aA.w)', tor: `vec3(cos(q) * d, mix(${y(m.dol + 0.12 * m.H - m.i.y1)}, 30., t), sin(q) * d)`, promien: 'R * (.10 + .22 * t) * (.7 + .6 * aA.w)' });
  return [deszcz, para].filter(Boolean);
}
