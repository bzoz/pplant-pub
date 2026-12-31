// Awarie na makiecie. Wszystko wynika ze stanu modelu: tu powstaje tylko obraz tego, co model juz policzyl.
import * as THREE from 'three';
import { Shader, tier } from './tier.js';
import { shared, base, LIGHT, FINISH, clipped } from './look.js';
import { Solid, GROUP as G, TAU, TEX, paint, w, vec } from './solid.js';
import { random } from './site.js';
import { HEAD, own } from './fluid.js';
import { bang, wreckage, inside } from './lwr.js';
import { sheltered, whirled, burning, tray } from './shelter.js';

/** Co rozrywa ktory wybuch: lekka hale nad reaktorem, obudowe, szyb reaktora RBMK, dach, w ktory uderza jego pokrywa, albo turbine. */
export const WRECK = { hall: 1, dome: 2, core: 3, roof: 4, turbine: 5 };
/** Dodane do numeru wybuchu: kawalek, ktorego przed nim nie widac. */
const HIDDEN = 8;

/**
 * Tablica losow kawalkow: srodek i wybuch, za czym ida, gdzie spadna i jak sie obroca. Cztery punkty tekstury na kawalek.
 * `open`: pod golym niebem kawalki leca daleko i tak ciezko jak naprawde, a na stole nie moga spasc z podstawy.
 */
export function partTable(c, open) {
  const all = [...c.s.parts, ...c.m.parts.slice(1), ...c.stage.parts.slice(1), ...c.around.parts.slice(1)], rows = Math.max(1, Math.ceil(all.length * 4 / 256)), d = new Float32Array(rows * 1024);
  all.forEach((q, k) => {
    if (!q) return; if (open && q.far) q = { ...q, ...q.far }; const mid = q.mid ?? q.lo.map((v, i) => (v + q.hi[i]) / 2);
    d.set([...mid, (q.wreck ?? 0) + (q.hidden ? HIDDEN : 0), (q.host ?? -1) + 1, q.whole ? 1 : 0, q.whole ? q.edge ?? q.hi[2] : 0, q.T ?? 1, ...(q.land ?? mid), q.hop ?? 0, ...(q.axis ?? [1, 0]), q.turn ?? 0, q.wait ?? 0], 16 * k);
  });
  const t = new THREE.DataTexture(d, 256, rows, THREE.RGBAFormat, THREE.FloatType); t.needsUpdate = true; return t;
}

// ---- Dokad leca kawalki ----------------------------------------------------------------------------------------

/**
 * Losuje los kawalka `mid` o rozmiarach `size`: kierunek `n`, a potem miejsce na trawie, drodze albo sasiednim dachu, w ktorym nic
 * waznego nie stoi. `from` to srodek wybuchu: dalsze kawalki ruszaja chwile pozniej.
 */
export function thrower(c, seed, from, wreck) {
  const r = random(seed), q = random(seed + 500), { M, base, hill } = c, tower = M.find('tower'), con = M.find('containment');
  const inHill = (x, z) => hill && x > hill.x0 - hill.sl && x < hill.x1 + hill.sl && Math.abs(z) < hill.z1 + hill.sl;
  const laid = [];
  const spot = (x, z, big, k) => {
    if (k < 26 && laid.some(q => Math.hypot(q[0] - x, q[1] - z) < (q[2] + big) * 0.8)) return null;
    if (x < base.x0 + 24 + big || x > base.x1 - 24 - big || z < base.z0 + 24 + big || z > base.z1 - 24 - big) return null;
    if (tower && Math.hypot(x - tower.cx, z) < tower.hw + 24 + big || inHill(x, z)) return null;
    if (con && !c.boxed && Math.hypot(x - con.cx, z) < con.hw + 20 + big) return null;
    const h = c.houses.find(q => x > q.x0 - big && x < q.x1 + big && Math.abs(z) < q.D + big);
    if (!h) return 0.5;
    // Na dach sasiada tylko tak, zeby sie zmiescic; w glab wlasnej hali nie.
    return !h.big && x > h.x0 + big && x < h.x1 - big && Math.abs(z) < h.D - big ? h.top + 1 : null;
  };
  /** To samo w prawdziwym terenie: gdzie spada, wynika z predkosci i ciazenia (`g` w jednostkach rysunku). */
  const U = M.unit, g = 9.81 * U, down = [];
  const open = (mid, size, n, o) => {
    const wide = Math.max(...size) / 2, thin = size.indexOf(Math.min(...size)), side = Math.hypot(n[0], n[2]), heavy = o.heavy ?? 1;
    for (let k = 0; k < 60; k++) {
      const a = side > 0.3 ? Math.atan2(n[2], n[0]) + (q() - 0.5) * (1.1 + k * 0.05) : q() * TAU, up = (o.up?.[0] ?? 5) + q() ** 1.3 * ((o.up?.[1] ?? 17) - (o.up?.[0] ?? 5)), fast = (o.fast?.[0] ?? 2.5) + q() ** 1.5 * ((o.fast?.[1] ?? 11) - (o.fast?.[0] ?? 2.5));
      const fall = y => { const v = up * U; return (v + Math.sqrt(Math.max(0, v * v + 2 * g * (mid[1] - y)))) / g; }; let T = fall(1), d = fast * U * T, x = mid[0] + Math.cos(a) * d, z = mid[2] + Math.sin(a) * d, y = 0.5;
      const b = wide * 0.8, h = c.houses.find(e => x > e.x0 - b && x < e.x1 + b && Math.abs(z) < e.D + b);
      if (h) { if (h.big || x < h.x0 + b || x > h.x1 - b || Math.abs(z) > h.D - b) continue; y = h.top + 1; T = fall(y); d = fast * U * T; x = mid[0] + Math.cos(a) * d; z = mid[2] + Math.sin(a) * d; if (x < h.x0 + b || x > h.x1 - b || Math.abs(z) > h.D - b) continue; }
      if (tower && Math.hypot(x - tower.cx, z) < tower.hw + 24 + b || inHill(x, z) || con && !c.boxed && Math.hypot(x - con.cx, z) < con.hw + 20 + b) continue;
      if (k < 30 && down.some(e => Math.hypot(e[0] - x, e[1] - z) < (e[2] + b) * 0.7)) continue;
      down.push([x, z, b]); const lean = (q() - 0.5) * 0.3, u = [Math.cos(a), Math.sin(a)], m = 1 + Math.floor(q() * (o.roll ?? 2.4)), flat = thin === 1 ? Math.PI * m : Math.PI * (m - 0.5);
      return { land: [x, y + size[thin] / 2 + Math.abs(Math.sin(lean)) * wide * 0.8, z], axis: thin === 2 ? [1, 0] : thin === 0 ? [0, 1] : [-u[1], u[0]], turn: (q() < 0.5 ? -1 : 1) * (flat + lean), T, hop: g * T * T / 8 };
    }
    return null;
  };
  return (mid, size, n, o = {}) => {
    const far = open(mid, size, n, o) ?? undefined, wide = Math.max(...size) / 2, thin = size.indexOf(Math.min(...size)), side = Math.hypot(n[0], n[2]);
    let land = null, d = 0, u = [1, 0];
    for (let k = 0; k < 40 && !land; k++) {
      const a = side > 0.3 ? Math.atan2(n[2], n[0]) + (r() - 0.5) * (1 + k * 0.06) : r() * TAU; d = (o.near ?? 60) + r() ** 1.4 * (o.far ?? 330) + k * 3; u = [Math.cos(a), Math.sin(a)];
      const x = mid[0] + u[0] * d, z = mid[2] + u[1] * d, y = spot(x, z, wide * 0.8, k); if (y !== null) { land = [x, y, z]; laid.push([x, z, wide * 0.8]); }
    }
    if (!land) return { wreck, mid, land: mid, turn: 0, far };
    // Plyta kladzie sie na plask, jednym brzegiem oparta o to, co lezy pod nia.
    const lean = (r() - 0.5) * 0.36, k = 1 + Math.floor(r() * 2), flat = thin === 1 ? Math.PI * k : Math.PI * (k - 0.5);
    const axis = thin === 2 ? [1, 0] : thin === 0 ? [0, 1] : [-u[1], u[0]];
    land[1] += size[thin] / 2 + Math.abs(Math.sin(lean)) * wide * 0.8;
    return { wreck, mid, land, axis, turn: (r() < 0.5 ? -1 : 1) * (flat + lean), hop: (o.hop ?? 60) * (0.6 + r()), T: 1.15 + d / 260 + r() * 0.5, wait: Math.hypot(...mid.map((v, i) => v - from[i])) / 1500 + r() * 0.05, far };
  };
}
/** Gruz, ktorego przed wybuchem nie widac: kawalki betonu, a w Czarnobylu grafit i paliwo z rdzenia. */
export function rubble(c, wreck, from, R, list, seed) {
  const cast = thrower(c, seed, from, wreck), r = random(seed + 1);
  for (const [f, count, size, o] of list) for (let k = 0; k < count; k++) {
    const a = r() * TAU, q = Math.sqrt(r()) * R, mid = [from[0] + q * Math.cos(a), from[1] + (r() - 0.5) * 30, q * Math.sin(a) + from[2]], s = size.map(v => v * (0.6 + 0.8 * r())), e = r() * TAU;
    const fate = cast(mid, s, [Math.cos(e), 0.2, Math.sin(e)], o);
    const late = (fate.wait ?? 0) + r() * (o.late ?? 0); c.s.with({ ...fate, hidden: true, turn: fate.turn + r() * 1.2, wait: late, far: fate.far && { ...fate.far, wait: late, turn: fate.far.turn + (r() - 0.5) * 9 } }, () => c.s.box(mid.map((v, i) => v - s[i] / 2), mid.map((v, i) => v + s[i] / 2), f, { bevel: Math.min(...s) * 0.18 }));
  }
}

/** Kopula obudowy z klinow: cala wyglada jak jedna skorupa, a wybuch wodoru rozrzuca ja na kawalki. */
export function dome(c, i, profile, T, f, into) {
  const s = c.s, cast = thrower(c, 77, [i.cx, i.y1 - 60, 0], WRECK.dome), r = random(78), n = profile.length - 1;
  const P = (q, a, b) => { const R = Math.max(0, q[0] - b * q[2]), y = q[1] - b * q[3]; return [i.cx + R * Math.cos(a), y, R * Math.sin(a)]; };
  for (let j = 0; j < n; j++) {
    const [p, q] = [profile[j], profile[j + 1]], m = Math.max(4, Math.round(TAU * p[0] / 62)), cut = q[0] < 1;
    for (let k = 0; k < m; k++) {
      // Zaden styk klinow nie lezy w plaszczyznie rysunku, bo tam zwykle idzie noz.
      const a = TAU * (k + 0.5) / m, b = TAU * (k + 1.5) / m, h = (a + b) / 2, mid = [0, 1, 2].map(t => (P(p, h, 0.5)[t] + P(q, h, 0.5)[t]) / 2), wide = (b - a) * p[0], high = Math.hypot(q[0] - p[0], q[1] - p[1]);
      // Dolny pierscien zostaje poszarpany, a czesc klinow spada na dno obudowy.
      if (j === 0 && r() < 0.42) { s.one(() => brick(s, P, p, q, a, b, T, f, into)); continue; }
      const drop = r() < 0.2, R = (i.hw - 60) * Math.sqrt(r()), e = r() * TAU;
      const fate = drop ? { wreck: WRECK.dome, mid, land: [i.cx + R * Math.cos(e), (c.well?.top ?? i.y0 + 16) + 8 + r() * 8, R * Math.sin(e) - 10], axis: [Math.cos(e), Math.sin(e)], turn: 2 + r() * 3, hop: 40, T: 1.5 + r() * 0.6, wait: r() * 0.1 } : cast(mid, [wide, T, high], [Math.cos(h), 0.6, Math.sin(h)], { hop: 150, near: 90, far: 420 });
      s.with(fate, () => s.one(() => brick(s, P, p, q, a, b, T, f, into)));
    }
    if (cut) break;
  }
}
/** Klin skorupy miedzy katami a i b oraz punktami obrysu p i q [promien, wysokosc, normalna]. */
function brick(s, P, p, q, a, b, T, f, into) {
  const m = 2, row = (o, d, g) => { const id = []; for (let k = 0; k <= m; k++) { const h = a + (b - a) * k / m; id.push(s.vertex(P(o, h, d * T), [o[2] * Math.cos(h) * (d ? -1 : 1), o[3] * (d ? -1 : 1), o[2] * Math.sin(h) * (d ? -1 : 1)], h * p[0], o[1], g)); } return id; };
  for (const [d, g] of [[0, f], [1, into]]) { const u = row(p, d, g), v = row(q, d, g); for (let k = 0; k < m; k++) s.quad(u[k], u[k + 1], v[k + 1], v[k]); }
  const wall = (l, e) => s.quad(...l.map((v, k) => s.vertex(v, e, k & 1 ? T : 0, k > 1 ? T : 0, f)));
  wall([P(p, a, 0), P(q, a, 0), P(q, a, T), P(p, a, T)], [Math.sin(a), 0, -Math.cos(a)]); wall([P(p, b, 0), P(q, b, 0), P(q, b, T), P(p, b, T)], [-Math.sin(b), 0, Math.cos(b)]);
  for (const [o, e] of [[p, -1], [q, 1]]) for (let k = 0; k < m; k++) { const h = a + (b - a) * k / m, g = a + (b - a) * (k + 1) / m; if (o[0] > 1) wall([P(o, h, 0), P(o, g, 0), P(o, g, T), P(o, h, T)], [-o[3] * Math.cos((h + g) / 2) * e, o[2] * e, -o[3] * Math.sin((h + g) / 2) * e]); }
}

// ---- Czastki ---------------------------------------------------------------------------------------------------

export const STEAM = 0, SMOKE = 1, FIRE = 2, WATER = 3, SPARK = 4, BUBBLE = 5, CHIP = 6, DUST = 7, GLOW = 8, BLAZE = 9;
export const KIND = { STEAM, SMOKE, FIRE, WATER, SPARK, BUBBLE, DUST, BLAZE };
// Na ekranie miesci sie wielki wybuch, a gogle rysuja wszystko dwa razy.
/** Ile czastek, o ile wiekszych i najwyzej ile naraz: w goglach malo, a na ekranie tyle, ile udzwignie karta. */
export const air = () => base.rich ? tier.air : LEAN;
const LEAN = [0.35, 1.3, 760], MOST = 2600, WIDTH = 18, WIND = 34;
//             ciezar  opor  unoszenie  wzrost  krycie
const NATURE = [[0, 2.6, 46, 1.9, 0.34], [0, 1.5, 62, 1.7, 0.62], [0, 2.4, 90, 1.5, 0.85], [430, 0.25, 0, 0.5, 0.8], [300, 0.7, 0, 0, 1], [0, 3, 74, 0.6, 0.8], [430, 0.3, 0, 0, 1], [0, 3.2, 8, 2.2, 0.42], [0, 1, 0, 0.3, 0.2], [0, 1.9, 120, 1.3, 0.95]];

/** Para, dym, ogien, krople, iskry i babelki: liczy je procesor, a rysuje jedno wywolanie. */
class Puffs {
  constructor() {
    this.n = 0; this.d = new Float32Array(MOST * WIDTH); this.r = random(9); this.order = []; this.key = new Float32Array(MOST); this.cages = [];
    const g = this.g = new THREE.InstancedBufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0]), 3)); g.setIndex([0, 1, 2, 0, 2, 3]);
    for (const k of ['aP', 'aQ', 'aV']) { const a = new THREE.InstancedBufferAttribute(new Float32Array(4 * MOST), 4); a.setUsage(THREE.DynamicDrawUsage); g.setAttribute(k, a); }
    g.instanceCount = 0;
    const m = new Shader({ transparent: true, depthWrite: false, premultipliedAlpha: true, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, uniforms: own(), vertexShader: /* glsl */`
attribute vec4 aP, aQ, aV; ${HEAD}
varying vec2 vQ; varying vec4 vK; varying float vS; varying vec2 vL; varying vec3 vC;
void main() {
  vec3 eye = (uInv * vec4(cameraPosition, 1.)).xyz, C = aP.xyz, f = normalize(eye - C), x, y; float L = aV.w;
  if (L > 0.) { y = aV.xyz - f * dot(aV.xyz, f); float l = length(y); y = l > .01 ? y / l : vec3(0., 1., 0.); x = cross(y, f); }
  else { x = normalize(cross(vec3(0., 1., 0.), f)); y = cross(f, x); float c = cos(aQ.z), s = sin(aQ.z); vec3 u = x * c + y * s; y = y * c - x * s; x = u; }
  vec3 P = C + x * position.x * aP.w + y * position.y * (aP.w + L);
  // Klab tuz przy oku nie zaslania calego widoku.
  vQ = position.xy; vC = C + (x * position.x + y * position.y) * aP.w; vK = aQ; vK.y *= smoothstep(1.1, 3.2, distance(eye, C) / max(aP.w, 1.)); vS = fract(aQ.z * .37); vL = L > 0. ? vec2(0., 1.) : aV.xy; gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.);
}`, fragmentShader: /* glsl */`
${HEAD}${LIGHT} uniform vec3 uAir, uFireC; uniform vec4 uFire; uniform float uLamps; varying vec2 vQ; varying vec4 vK; varying float vS; varying vec2 vL; varying vec3 vC;
void main() {
  int k = int(vK.x + .5); float d = length(vQ), a = vK.y, h = vK.w; vec4 o;
  if (k == ${WATER}) { float q = (1. - vQ.x * vQ.x) * (1. - vQ.y * vQ.y) * a; o = vec4(vec3(.50, .70, .92) * q, q * .8); }
  else if (k == ${SPARK}) { float q = max(1. - abs(vQ.x), 0.) * (1. - vQ.y * vQ.y) * a; o = vec4(mix(vec3(1., .16, .02), vec3(1., .72, .30), h) * q * 1.7, q * .3); }
  else if (k == ${CHIP}) { if (max(abs(vQ.x), abs(vQ.y)) > .8) discard; o = vec4(vec3(.11, .10, .09) * (1. + .5 * vQ.y) * a, a); }
  else if (k == ${BLAZE}) {
    // Klab ognia: w srodku zolty, na brzegach czerwony, a gdy stygnie, robi sie z niego czarny dym.
    vec2 u = vQ * .26 + vec2(vS, fract(vS * 5.7)); float n = texture2D(uNoise, u + uTime * .012).r, m = texture2D(uNoise, u * 2.9 - uTime * .03).a, e = smoothstep(1., .30, d + (n - .5) * 1.2 + (m - .5) * .35), q = e * a; if (q < .004) discard;
    float t = h * 1.55 - .62 + (n - .5) * 1.5 + (m - .5) * .5 - d * .28; vec3 c = uAir * mix(vec3(.012, .011, .012), vec3(.16, .15, .15), clamp(.5 + .4 * vQ.y + (n - .5), 0., 1.));
    c += (vec3(.85, .085, .008) * smoothstep(-.25, .25, t) + vec3(1.15, .42, .04) * smoothstep(.12, .62, t) + vec3(1.2, .85, .38) * smoothstep(.55, 1.15, t)) * (.35 + .9 * e); if (uFire.w > 1000.) c += uFireC * (.03 + .09 * n) * max(1. - distance(uFire.xyz, vC) / 900., 0.); o = vec4(c * q, q);
  }
  else if (k == ${GLOW}) { float q = max(1. - d, 0.); q *= q * a; o = vec4(mix(vec3(.30, .48, 1.), vec3(1., .30, .07), h) * q, q * .02); }
  else if (k == ${BUBBLE}) { float q = smoothstep(1., .8, d) * (.25 + .75 * smoothstep(.45, .9, d) + .6 * smoothstep(.35, 0., length(vQ - vec2(-.3, .4)))) * a; o = vec4(vec3(.72, .84, .95) * q, q * .8); }
  else {
    vec2 u = vQ * .30 + vec2(vS, fract(vS * 7.3)); float n = texture2D(uNoise, u + uTime * .006).r, m = texture2D(uNoise, u * 2.6 - uTime * .02).a, e = smoothstep(1., .15, d + (n - .5) * 1.1 + (m - .5) * .4);
    if (e * a < .004) discard;
    float l = clamp(.55 + .32 * vQ.y - .2 * vQ.x + (n - .5) * .9, 0., 1.);
    if (k == ${FIRE}) { float q = e * a; vec3 c = mix(mix(vec3(.55, .05, .01), vec3(1., .30, .04), smoothstep(0., .5, h)), vec3(1., .74, .34), smoothstep(.45, 1., h * (.6 + .8 * n))); o = vec4(c * q * 1.05, q * .44); }
    else { vec3 c = (uAir + vec3(.62, .54, .42) * uLamps * vL.x) * vL.y * (k == ${STEAM} ? mix(vec3(.24, .29, .37), vec3(.90, .90, .89), l) : k == ${DUST} ? mix(vec3(.16, .14, .12), vec3(.52, .47, .40), l) : mix(vec3(.028, .026, .028), vec3(.27, .26, .26), l * l));
      c += vec3(1., .26, .04) * h * (.35 + 1.1 * max(n - .35, 0.));
      // Dym nad pozarem swieci od dolu.
      if (uFire.w > 0.) { float f = max(1. - distance(uFire.xyz, vC) / (uFire.w > 1000. ? uFire.w - 700. : uFire.w * 1.1), 0.); c += uFireC * f * f * (.02 + .10 * (.5 - .5 * vQ.y) * (.4 + n)) * (k == ${STEAM} ? 1.6 : 1.); } float q = e * a; o = vec4(c * q, q); }
  }
  gl_FragColor = vec4(o.rgb / max(o.a, .001), 1.);
  ${FINISH}
  gl_FragColor = vec4(gl_FragColor.rgb * o.a, k == ${FIRE} || k == ${SPARK} || k == ${GLOW} ? o.a * .4 : o.a);
}` });
    this.mesh = new THREE.Mesh(g, m); this.mesh.frustumCulled = false; this.mesh.matrixAutoUpdate = false; this.mesh.renderOrder = 6;
  }
  clear() { this.n = 0; this.g.instanceCount = 0; }
  /** `count` czastek na raz; ulamek to szansa na jedna wiecej. `o`: at, wide, v, spread, size, life, cage, heat. */
  puff(kind, count, o) {
    const { r, d } = this, k = NATURE[kind]; let n = Math.floor(count + r());
    const most = air()[2]; while (n-- > 0 && this.n < most) {
      const i = WIDTH * this.n++, s = o.spread ?? 0, u = () => r() + r() - 1, W = o.wide ?? 0, H = o.high ?? W, D = o.deep ?? W;
      d.set([o.at[0] + u() * W, o.at[1] + u() * H, o.at[2] + u() * D, o.v[0] + u() * s, o.v[1] + u() * s, o.v[2] + u() * s * (o.thin ?? 1), 0, (o.life ?? 2) * (0.7 + 0.6 * r()), (o.size ?? 10) * (0.7 + 0.6 * r()), kind, r() * TAU, (o.cage ?? -1), (o.heat ?? 0), k[4] * (o.alpha ?? 1), (r() - 0.5) * 0.6, o.top ?? 1e6, o.grow ?? 1, o.lift ?? 1], i);
    }
  }
  step(dt) {
    const { d } = this;
    for (let k = 0; k < this.n; k++) {
      const i = WIDTH * k, q = NATURE[d[i + 9]]; d[i + 6] += dt;
      if (d[i + 6] >= d[i + 7]) { this.n--; if (k < this.n) d.copyWithin(i, WIDTH * this.n, WIDTH * (this.n + 1)); k--; continue; }
      const f = Math.exp(-q[1] * dt); for (let a = 3; a < 6; a++) d[i + a] *= f; d[i + 4] += (q[2] * d[i + 17] * q[1] - q[0]) * dt; if (d[i + 17] > 1) d[i + 3] += WIND * q[1] * dt * Math.min(1, Math.max(0, d[i + 1] - 500) / 900); d[i] += d[i + 3] * dt; d[i + 1] += d[i + 4] * dt; d[i + 2] += d[i + 5] * dt; d[i + 10] += d[i + 14] * dt;
      if (d[i + 1] > d[i + 15]) d[i + 6] = d[i + 7];
      const c = this.cages[d[i + 11]], soft = d[i + 9] <= SMOKE, s = d[i + 8] * (soft ? 1.1 + q[3] * d[i + 16] * d[i + 6] / d[i + 7] : 1); let low = 1;
      if (c) {
        low = c.y0; const x = d[i] - c.x, z = d[i + 2], half = Math.min(s * (soft ? 0.64 : 0.5), (c.R ?? Math.min(c.D, (c.x1 - c.x0) / 2)) * 0.8), up = Math.min(s * (soft ? 0.6 : 0.5), (c.y1 - low) * 0.45);
        if (c.R) { const l = Math.hypot(x, z), m = c.R - half; if (l > m && d[i + 1] < c.y1) { const e = Math.max(m, 0) / l; d[i] = c.x + x * e; d[i + 2] = z * e; } } else if (d[i + 1] < c.y1) { d[i] = Math.min(c.x1 - half, Math.max(c.x0 + half, d[i])); d[i + 2] = Math.min(c.D - half, Math.max(half - c.D, z)); }
        if (!c.open && d[i + 1] > c.y1 - up) { d[i + 1] = c.y1 - up; const v = d[i + 4]; if (soft && v > 30) { d[i + 3] += 0.7 * v * Math.cos(d[i + 10]); d[i + 5] += 0.7 * v * Math.sin(d[i + 10]); } d[i + 4] *= 0.4; }
      }
      if (d[i + 1] < low) { d[i + 1] = low; if (q[0]) { d[i + 3] *= 0.4; d[i + 5] *= 0.4; d[i + 4] = Math.abs(d[i + 4]) * 0.25; d[i + 6] += dt * 3; } }
    }
  }
  /** Od najdalszej do najblizszej, bo dym zaslania to, co za nim. Czastki w pomieszczeniu nie wychodza przed plaszczyzne ciecia. */
  draw(eye) {
    const { d, key, order } = this, [P, Q, V] = ['aP', 'aQ', 'aV'].map(k => this.g.attributes[k]); order.length = this.n;
    for (let k = 0; k < this.n; k++) { const i = WIDTH * k; order[k] = k; key[k] = (d[i] - eye.x) ** 2 + (d[i + 1] - eye.y) ** 2 + (d[i + 2] - eye.z) ** 2; }
    order.sort((a, b) => key[b] - key[a]);
    order.forEach((k, n) => {
      const i = WIDTH * k, t = d[i + 6] / d[i + 7], kind = d[i + 9], q = NATURE[kind], c = this.cages[d[i + 11]], cut = c ? shared.uCut.value[c.group] : 1e6;
      const fade = kind === GLOW ? Math.sin(Math.PI * t) : kind === BLAZE ? Math.min(1, t * 14) * (1 - t ** 3) : kind === FIRE || kind === SPARK ? 1 - t * t : kind === WATER || kind === CHIP || kind === BUBBLE ? Math.min(1, 6 * (1 - t)) : Math.min(1, Math.max(t * 9, kind === STEAM ? 11 * d[i + 6] : 0)) * (1 - t) ** 1.2, size = d[i + 8] * (1 + q[3] * t * d[i + 16]);
      P.array.set([d[i], d[i + 1], Math.min(d[i + 2], cut + 1), size], 4 * n); Q.array.set([kind, fade * d[i + 13] * (cut < -c?.R ? 0 : 1), d[i + 10], d[i + 12] * (kind === GLOW ? 1 : kind === FIRE || kind === SPARK || kind === BLAZE ? 1 - t : Math.max(0, 1 - 2.2 * Math.max(t, d[i + 6] / 5)))], 4 * n);
      const L = kind === WATER || kind === SPARK; V.array.set([L ? d[i + 3] : c ? 0.85 : 0.06, L ? d[i + 4] : kind === STEAM ? 0.76 + 0.34 * (Math.abs(d[i + 14]) * 91 % 1) : 1, d[i + 5], kind === WATER ? 2 + Math.hypot(d[i + 3], d[i + 4], d[i + 5]) * 0.022 : kind === SPARK ? 1 + Math.hypot(d[i + 3], d[i + 4], d[i + 5]) * 0.03 : 0], 4 * n);
    });
    for (const a of [P, Q, V]) { a.clearUpdateRanges(); a.addUpdateRange(0, 4 * this.n); a.needsUpdate = true; }
    this.g.instanceCount = this.n;
  }
}

// ---- Stopiony rdzen --------------------------------------------------------------------------------------------

export const EMBER = /* glsl */`
vec3 ember(float t) { float k = clamp((t - 650.) / 2100., 0., 1.); return vec3(.95, .075, .006) * smoothstep(0., .36, k) + vec3(.45, .30, .03) * smoothstep(.28, .85, k) + vec3(.10, .22, .10) * smoothstep(.7, 1.1, k); }`;

/** Stop na dnie zbiornika, struga przez przepalone dno i kopiec na betonie: jedna siatka, ktora cala uklada shader z liczb modelu. */
function makeMelt(c, home, floor) {
  const T = 11, R = home.hw - T, rc = Math.max(home.r - T, 4), at = [], idx = [], N = 36;
  const sheet = (part, rows, f, turn) => { const b = at.length / 4; for (let j = 0; j <= rows; j++) for (let k = 0; k <= N; k++) at.push(part, ...f(j / rows), TAU * k / N); for (let j = 0; j < rows; j++) for (let k = 0; k < N; k++) { const p = b + j * (N + 1) + k; idx.push(...(turn ? [p, p + N + 2, p + 1, p, p + N + 1, p + N + 2] : [p, p + 1, p + N + 2, p, p + N + 2, p + N + 1])); } };
  // Czesc, promien albo wysokosc 0..1, strona, kat.
  for (const s of [1, -1]) { sheet(0, 7, t => [t, s], s < 0); sheet(2, 9, t => [t, s], s < 0); }
  sheet(1, 14, t => [t, 0]); sheet(3, 1, t => [t, 0], true);
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array(at.length / 4 * 3), 3)); g.setAttribute('aM', new THREE.BufferAttribute(new Float32Array(at), 4)); g.setIndex(idx);
  const m = new Shader({ side: THREE.DoubleSide, uniforms: own({ uMelt: { value: new THREE.Vector4() }, uHeap: { value: new THREE.Vector4() }, uPot: { value: new THREE.Vector4(home.cx, home.y0 + T, R, rc) }, uDrop: { value: new THREE.Vector3(home.y0, floor, home.hw * 0.2) } }), vertexShader: /* glsl */`
attribute vec4 aM; ${HEAD} uniform vec4 uMelt, uHeap, uPot; uniform vec3 uDrop;
varying vec3 vP, vN; varying float vKind, vCut, vT; varying vec3 vEye;
float bowl(float r) { float e = max(r - (uPot.z - uPot.w), 0.); return uPot.w - sqrt(max(uPot.w * uPot.w - e * e, 0.)); }
void main() {
  int k = int(aM.x + .5); float a = aM.w, t = aM.y; vec3 P; vec2 d = vec2(cos(a), sin(a)); vKind = aM.x; vT = t; vCut = uCut[k == 0 || k == 3 ? 2 : 1]; bool on = true; vN = vec3(0., 1., 0.);
  if (k == 0) {
    float h = uMelt.y, l = h >= uPot.w ? uPot.z : uPot.z - uPot.w + sqrt(max(uPot.w * uPot.w - (uPot.w - h) * (uPot.w - h), 0.)), r = t * l * .985; on = h > .5;
    P = vec3(uPot.x + d.x * r, uPot.y + (aM.z > 0. ? h + sin(a * 3. + uTime * .7) * t * .5 : min(bowl(r) + 1.6, h)), d.y * r); if (aM.z < 0.) vN = vec3(0., -1., 0.);
  } else if (k == 1) {
    float r = uDrop.z * uMelt.z * (.5 + .13 * sin(uTime * 17. - t * 18.)) * (1. - .35 * t), y = mix(uDrop.x + 4., uDrop.y, t * uMelt.w); on = uMelt.z > .01;
    P = vec3(uPot.x + d.x * r + 3. * sin(uTime * 6. - t * 10.) * t, y, d.y * r); vN = vec3(d.x, 0., d.y);
  } else if (k == 2) {
    float n = 1. + .10 * sin(a * 3. + 1.) + .07 * sin(a * 7. + 2.) + .05 * sin(a * 13.), r = t * uHeap.x * n, e = 1. - t * t; on = uHeap.x > 2.;
    P = vec3(uPot.x + d.x * r, uDrop.y - 1. + (aM.z > 0. ? uHeap.y * (.35 * sqrt(e) + .65 * e * e) + 1.3 * sin(a * 5. + t * 9.) * e * t : 0.), d.y * r); vN = normalize(vec3(d.x * t, aM.z * 1.2, d.y * t));
  } else { float r = uDrop.z * .62; on = uHeap.x > 2.; P = vec3(uPot.x + d.x * r, uDrop.x - 2. + t * ${(T + 4).toFixed(1)}, d.y * r); vN = vec3(d.x, 0., d.y); }
  vP = P; vEye = (uInv * vec4(cameraPosition, 1.)).xyz; gl_Position = on ? projectionMatrix * modelViewMatrix * vec4(P, 1.) : vec4(2., 2., 2., 1.);
}`, fragmentShader: /* glsl */`
${HEAD}${LIGHT}${EMBER} uniform vec4 uMelt; varying vec3 vP, vN; varying float vKind, vCut, vT; varying vec3 vEye;
void main() {
  if (vP.z > vCut) discard; bool cap = !gl_FrontFacing && vCut < 1e5; vec3 P = vP, N = normalize(vN);
  if (vKind > .5 && vKind < 1.5) cap = false;
  if (cap) { P = vEye + (vP - vEye) * (vCut - vEye.z) / min(vP.z - vEye.z, -.001); N = vec3(0., 0., 1.); }
  vec2 u = (cap ? P.xy : P.xz) / 46.; float n = texture2D(uNoise, u + uTime * .004).r, m = texture2D(uNoise, u * 2.3 - uTime * .003).a, T = uMelt.x;
  // Skorupa stygnie pierwsza, a w pekniecia widac goracy srodek.
  float crack = smoothstep(.10, .0, abs(n - .5)) , skin = cap ? .92 : mix(.62 + .5 * smoothstep(1400., 2600., T), 1., crack);
  vec3 g = ember(T * skin * (.86 + .28 * m)); if (vKind > .5 && vKind < 1.5) g = ember(2500. + 300. * m) * 1.2;
  if (vKind > 2.5) g *= uMelt.z > .01 ? 1. : .25;
  vec3 V = normalize(vEye - P), o = lit(vec3(.07, .06, .055) * (.7 + .6 * n), N, V, .8, .1, uFill * .5, .4);
  gl_FragColor = vec4(o + g * (.55 + .75 * n), 1.);
  ${FINISH}
}` });
  m.uniforms.uFloor.value = c.M.floor;
  const mesh = new THREE.Mesh(g, m); mesh.frustumCulled = false; mesh.matrixAutoUpdate = false; mesh.visible = false; return mesh;
}

// ---- Rozdarcie i fala ------------------------------------------------------------------------------------------

/** Poszarpane platki blachy dookola dziury: rura w plaszczyznie rysunku, kierunek `dir`, promien `R`. */
function makeCrack() {
  const m = new Shader({ side: THREE.DoubleSide, uniforms: own({ uGroup: { value: G.pipes } }), vertexShader: /* glsl */`
varying vec3 vP, vN; varying vec3 vEye; ${HEAD} void main() { vP = position; vN = normal; vEye = (uInv * vec4(cameraPosition, 1.)).xyz; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }`, fragmentShader: /* glsl */`
${HEAD}${LIGHT} uniform int uGroup; varying vec3 vP, vN; varying vec3 vEye;
void main() { if (vP.z > uCut[uGroup] + .5) discard; vec3 N = normalize(vN); if (!gl_FrontFacing) N = -N; float n = texture2D(uNoise, vP.xy / 24.).a; vec3 c = lit(gl_FrontFacing ? vec3(.34, .33, .33) : vec3(.10, .085, .08), N, normalize(vEye - vP), .45, .7, uFill * .7, 1.); gl_FragColor = vec4(c * (.6 + .8 * n), 1.); ${FINISH} }` });
  const mesh = new THREE.Mesh(new THREE.BufferGeometry(), m); mesh.frustumCulled = false; mesh.matrixAutoUpdate = false; mesh.visible = false;
  mesh.tear = (at, dir, R, group) => {
    const r = random(21), u = [-dir[1], dir[0], 0], P = [], N = [], n = 9, d = [dir[0], dir[1], 0], v = [0, 0, 1];
    const p = (a, q, h) => [0, 1, 2].map(k => at[k] + (u[k] * Math.cos(a) + v[k] * Math.sin(a)) * q + d[k] * h);
    for (let k = 0; k < n; k++) {
      const a = TAU * k / n, b = TAU * (k + 0.92) / n, m = (a + b) / 2 + (r() - 0.5) * 0.3, tall = R * (0.7 + 0.8 * r()), wide = R * (1.25 + 0.5 * r());
      const q = [p(a, R, -2), p(b, R, -2), p((a + m) / 2, R * 1.12, tall * 0.55), p((b + m) / 2, R * 1.12, tall * 0.55), p(m, wide, tall)];
      for (const t of [[0, 1, 3], [0, 3, 2], [2, 3, 4]]) { const [x, y, z] = t.map(i => q[i]); const e = vec.unit(vec.cross(vec.sub(y, x), vec.sub(z, x))); for (const s of [x, y, z]) { P.push(...s); N.push(...e); } }
    }
    mesh.geometry.dispose(); mesh.geometry = new THREE.BufferGeometry(); mesh.geometry.setAttribute('position', new THREE.BufferAttribute(new Float32Array(P), 3)); mesh.geometry.setAttribute('normal', new THREE.BufferAttribute(new Float32Array(N), 3));
    m.uniforms.uGroup.value = group; mesh.visible = true;
  };
  return mesh;
}
/** Tsunami: walec wody przechodzi przez cala makiete, stoi chwile i splywa. Ksztalt jak w grze (`scene::flood`). */
function makeWave(c) {
  const { x0, x1, z0, z1 } = c.base, nx = 120, nz = 24, at = [], idx = [];
  for (let j = 0; j <= nz; j++) for (let i = 0; i <= nx; i++) at.push(x0 + (x1 - x0) * i / nx, j === 0 || j === nz ? 0 : 1, z0 + (z1 - z0) * (Math.max(1, Math.min(nz - 1, j)) - 1) / (nz - 2));
  for (let j = 0; j < nz; j++) for (let i = 0; i < nx; i++) { const p = j * (nx + 1) + i; idx.push(p, p + 1, p + nx + 2, p, p + nx + 2, p + nx + 1); }
  // Boki makiety: bez nich pod tafla widac suchy teren.
  for (const x of [x0, x1]) for (let j = 0; j < nz; j++) { const p = at.length / 3, a = z0 + (z1 - z0) * j / nz, b = z0 + (z1 - z0) * (j + 1) / nz; at.push(x, 0, a, x, 0, b, x, 1, b, x, 1, a); idx.push(p, p + 1, p + 2, p, p + 2, p + 3); }
  const sheet = (at, idx) => { const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array(at), 3)); g.setIndex(idx); return g; }, g = sheet(at, idx);
  // W terenie fala nadchodzi z daleka i zalewa cala okolice, a po bokach schodzi do zera.
  const U = c.M.unit, X = [x0 - 90 * U, x1 + 230 * U], Z = 190 * U, NX = 190, NZ = 90, far = [], tri = []; for (let j = 0; j <= NZ; j++) for (let i = 0; i <= NX; i++) { const v = j / NZ * 2 - 1; far.push(X[0] + (X[1] - X[0]) * i / NX, 1, Z * (0.45 * v + 0.55 * v ** 3)); }
  for (let j = 0; j < NZ; j++) for (let i = 0; i < NX; i++) { const p = j * (NX + 1) + i; tri.push(p, p + 1, p + NX + 2, p, p + NX + 2, p + NX + 1); }
  const m = new Shader({ side: THREE.DoubleSide, transparent: true, depthWrite: true, premultipliedAlpha: true, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, uniforms: own({ uWave: { value: 0 }, uWide: { value: new THREE.Vector4(X[0], X[1], Z, 0) }, uEdge: { value: new THREE.Vector4(x0, x1, z0, z1) } }), vertexShader: /* glsl */`
${HEAD} uniform float uWave; uniform vec4 uEdge, uWide; varying vec3 vP; varying float vD, vH; varying vec3 vEye;
float tall(vec3 p) {
  float t = uWave, late = max(1. - t / 2.6, 0.), d = p.x - (uEdge.y - 520. * t + uWide.w * 2400. * late * late) + sin(p.z * .013 + t) * 34. + sin(p.z * .037) * 12., s = clamp(d / 170., 0., 1.), stay = t < 9. ? 1. : .0 + exp(-(t - 9.) / 3.2);
  vD = d; float roll = 34. * exp(-pow((d - 130.) / 80., 2.)), chop = sin(p.x * .021 + t * 2.3 + p.z * .011) * 4. + sin(p.x * .057 - t * 3.1 + p.z * .031) * 2.5;
  return (112. * s * s * (3. - 2. * s) + roll * step(0., d) + chop * s) * stay * (uWide.w > .5 ? smoothstep(0., .22, 1. - abs(p.z) / uWide.z) * smoothstep(uWide.x, uWide.x + 900., p.x) * smoothstep(uWide.y, uWide.y - 900., p.x) : 1.);
}
void main() { vec3 P = position; vH = tall(P); P.y = position.y * vH; vP = P; vEye = (uInv * vec4(cameraPosition, 1.)).xyz; gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.); }`, fragmentShader: /* glsl */`
${HEAD}${LIGHT} varying vec3 vP; varying float vD, vH; varying vec3 vEye;
void main() {
  if (vH < 1.) discard; vec3 N = normalize(cross(dFdx(vP), dFdy(vP))), V = normalize(vEye - vP); if (dot(N, V) < 0.) N = -N; bool side = abs(N.y) < .02; vec2 q = side ? (abs(N.x) > .7 ? vP.zy : vP.xy) * vec2(1., 2.) : vP.xz;
  float n = texture2D(uNoise, q / 150. + vec2(uTime * .10, 0.)).g, m = texture2D(uNoise, q / 60. + vec2(uTime * .16, .3)).a; if (!side) N = normalize(N + vec3(n - .5, 0., m - .5) * .5);
  float foam = clamp(exp(-max(vD - 60., 0.) / 160.) * (.35 + 1.3 * n) + smoothstep(.62, .8, n) * .5, 0., 1.), f = .04 + .96 * pow(1. - max(dot(N, V), 0.), 5.);
  vec3 c = mix(vec3(.030, .065, .075), vec3(.55, .60, .60), foam * .8) * (uFill * 1.6 + uSunC * .35 * max(dot(N, uSun), 0.)) + room(reflect(-V, N), .15) * f * .8; float a = min(.93, vH / 12.) * mix(.86, .97, foam);
  gl_FragColor = vec4(c, 1.); ${FINISH} gl_FragColor = vec4(gl_FragColor.rgb * a, a);
}` });
  const mesh = new THREE.Mesh(g, m); mesh.frustumCulled = false; mesh.matrixAutoUpdate = false; mesh.renderOrder = 4; mesh.visible = false; const wide = sheet(far, tri); mesh.spread = v => { mesh.geometry = v ? wide : g; m.uniforms.uWide.value.w = v ? 1 : 0; }; mesh.drop = () => { g.dispose(); wide.dispose(); }; return mesh;
}

/** Fala uderzeniowa: przez pol sekundy widac ja jako cienka, blada banke, w ktorej skrapla sie para. */
function makeShock() {
  const m = new Shader({ side: THREE.DoubleSide, transparent: true, depthWrite: false, premultipliedAlpha: true, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor, uniforms: own({ uAge: { value: 0 }, uBall: { value: new THREE.Vector4() } }), vertexShader: `${HEAD} uniform vec4 uBall; varying vec3 vN, vV; void main() { vec3 P = uBall.xyz + position * uBall.w; vN = position; vV = (uInv * vec4(cameraPosition, 1.)).xyz - P; gl_Position = P.y < 0. ? vec4(2., 2., 2., 1.) : projectionMatrix * modelViewMatrix * vec4(P, 1.); }`, fragmentShader: `uniform float uAge; uniform vec3 uAir, uFlash; uniform sampler2D uNoise; varying vec3 vN, vV; void main() { float x = 1. - abs(dot(normalize(vN), normalize(vV))), n = texture2D(uNoise, vec2(atan(vN.z, vN.x) * .35, vN.y * .8)).r, e = smoothstep(.60, .92, x) * smoothstep(1., .90, x) * smoothstep(.25, .75, n), a = e * .30 * (1. - uAge) * (1. - uAge); gl_FragColor = vec4(uAir * .9 + uFlash * .3, 1.); ${FINISH} gl_FragColor = vec4(gl_FragColor.rgb * a, a); }` });
  const mesh = new THREE.Mesh(new THREE.SphereGeometry(1, 96, 64), m); mesh.frustumCulled = false; mesh.matrixAutoUpdate = false; mesh.renderOrder = 7; mesh.visible = false; return mesh;
}

// ---- Calosc ----------------------------------------------------------------------------------------------------

/** Tyle sekund po zerwaniu pokrywy przychodzi drugi wybuch (w Czarnobylu 2-3 s; plaski widok w grze skraca to do 1,6 s), i tyle leje sie stop (`run.rs`). */
/** Ile sekund po zerwaniu pokrywy przychodzi drugi wybuch. W grze zegar i huk ma ona sama: patrz `SECOND` w src/scene_ruin.rs. */
export const beat = { second: 2.3 };
const POUR = 7, SPLASH = [[0.4, 1], [1.3, 0.55], [2.3, 0.85], [3.6, 0.5], [5, 0.75]];

export class Havoc {
  constructor(c, open) {
    this.c = c; const M = c.M; this.puffs = new Puffs(); this.puffs.mesh.material.uniforms.uFloor.value = M.floor;
    this.home = M.find('vessel') ?? M.find('pool'); this.con = M.hull ? null : M.find('containment'); this.zrzut = M.find('quench');
    const T = 16, con = this.con, cages = this.puffs.cages;
    if (con) cages.push({ x: con.cx, R: con.hw - T - 2, y0: con.y0 + T + 1, y1: con.y1 + (c.domeRise(con) + 40) * 0.62 - 40, group: G.containment });
    cages.push(...c.body?.cages ?? []);
    for (const h of c.houses) cages.push({ x0: h.x0 + 11, x1: h.x1 - 11, D: h.D - 11, y0: 1.7, y1: h.top - 14, group: G.walls, big: h.kind === 'reactor', fans: h.fans });
    if (M.hull) cages.push({ x0: M.hull.x0, x1: M.hull.x1, D: (M.hull.y1 - M.hull.y0) / 2 - 16, y0: M.hull.y0 + 16, y1: M.hull.y1 - 16, group: G.walls });
    // Stop w RBMK lezy na dolnej plycie, a potem splywa przez strop do basenu.
    const tub = this.tub = con ? null : c.body?.tub, pit = this.pit = c.body?.pit ?? this.home;
    this.dish = tray(M); this.floor = tub ? tub.floor : con ? con.y0 + T + (this.dish ? 7 : 0) : this.home ? c.under(this.home.cx, this.home.y0) : 0;
    this.melt = this.home && M.fuel !== 'magic' ? makeMelt(c, pit, this.floor) : null; this.crack = makeCrack(); this.wave = !M.hull && !M.engine ? makeWave(c) : null;
    this.wall = M.fuel === 'rbmk' ? makeShock() : null;
    this.meshes = [this.melt, this.crack, this.wave, this.wall, this.puffs.mesh].filter(Boolean);
    this.settle(open);
    const relief = M.pipes.filter(p => p.role === 'relief').flatMap(p => [p.pts[0], p.pts.at(-1)]).filter(p => con && Math.abs(p[0] - con.cx) < con.hw && p[1] > con.y0 && p[1] < con.y1).sort((a, b) => a[1] - b[1]); this.mouth = relief[0];
    this.clear();
  }
  /** Zbiornik zrzutowy PWR: bable przy dziurkach rury pod woda, a po peknieciu membrany slup pary z krocca. */
  _zrzut(S, i, rate) {
    const p = this.puffs, k = S[i.at + 4], out = S[i.at + 6], line = this.c.M.floor - S[i.at], [x, y, wide] = i.dysza, [a, b, z] = i.disk;
    if (k > 0.02 && line > y) p.puff(BUBBLE, rate(90 * Math.min(1, k + 0.3)), { at: [x, y - 5, -4], wide: wide * 0.45, high: 2, deep: 6, v: [0, -14, 4], spread: 12, size: 2.6, life: 1.6, cage: 0, top: line - 1 });
    if (out > 0.01) p.puff(STEAM, rate(70 * Math.min(1, out + 0.25)), { at: [a, b, z], wide: 5, high: 1, v: [0, 150, 0], spread: 34, size: 9, life: 2.6, cage: 0 });
  }
  /** Kiedy ktory kawalek uderza w ziemie: wtedy wzbija kurz. Na dworze (`open`) lot trwa dluzej niz na stole. */
  settle(open) {
    this.open = open; this.rest = [0, 0, 0, 0, 0]; this.falls = []; this.wave?.spread(open);
    for (const q of this.c.s.parts) if (q?.wreck && q.T) { const f = open && q.far ? { ...q, ...q.far } : q, k = q.wreck - 1, t = (f.wait ?? 0) + f.T, size = Math.max(...q.lo.map((v, i) => q.hi[i] - v)); this.rest[k] = Math.max(this.rest[k], 0.3 + (f.wait ?? 0) + 1.2 * f.T); if (size > 16) this.falls.push({ k, t, at: f.land, size }); }
    if (this.c.body) this.rest[2] = Math.max(this.rest[2], this.c.body.calm);
    this.falls.sort((a, b) => a.t - b.t);
  }
  /** Zwraca, czy cos sie rozlecialo i trzeba od nowa policzyc swiatlo. */
  clear() { const flew = shared.uWreck.value.some(t => t >= 0); shared.uWreck.value.fill(-1); this.puffs.clear(); for (const g of this.puffs.cages) g.open = false; this.was = {}; this.shake = 0; this.bombs = []; this.fires = []; this.heard = [['stop']]; this.flash = 0; this.shock = -1; this.fear = 0; this.lamps = 1; this.gas = null; this.flare = 0; this.pour = 0; this.fell = 0; this.heat = 0; this.mist = 0; shared.uLamps.value = 1; shared.uRuin.value = 0; shared.uFire.value.set(0, 0, 0, 0); this.crack.visible = false; if (this.melt) this.melt.visible = false; if (this.wave) this.wave.visible = false; if (this.wall) this.wall.visible = false; return flew; }
  /**
   * Od nowa, ale z tym, co juz sie stalo: stan niesie wiek kazdego zdarzenia (`View::since`), wiec ostatnie sekundy licza sie tu jeszcze raz, na sucho.
   * Zwraca, czy trzeba policzyc swiatlo.
   */
  join(S) {
    const flew = this.clear(); this.was.burn = S[61] > 0.5; const far = [S[72], S[73], S[74], S[75], S[76], S[55]], all = Math.max(...far); if (!(all > 0)) return flew;
    const T = Math.min(all, 18), n = Math.ceil(T * 15), dt = T / n, Q = S.slice(), keep = [17, 31, 19, 18, 37, 77].map(k => [k, S[k]]), late = [0, 1, 2, 3, 3, 4];
    for (let i = n - 1; i >= 0; i--) {
      const t = i * dt; keep.forEach(([k, v], j) => { Q[k] = far[late[j]] > t ? k === 19 ? Math.max(0.05, v) : v : 0; }); for (const k of [55, 44, 58]) Q[k] = S[k] > 0 ? Math.max(1e-4, S[k] - t) : 0; if (S[55] > 0 && S[55] <= t) Q[55] = 0; this.step(Q, dt);
    }
    const W = shared.uWreck.value, old = Math.max(0, all - T); for (let k = 0; k < 5; k++) if (W[k] >= 0 && W[k] > T - 2 * dt) W[k] = Math.min(60, W[k] + old);
    this.heard = [['stop']]; this.shake = Math.min(this.shake, 0.3); this.flash = 0; if (T > 1) this.shock = -1; return true;
  }
  /** Pokazuje wszystko, co zwykle jest ukryte; oddaje funkcje, ktora to znowu chowa. */
  rig() {
    this.crack.tear([0, -1e5, 0], [1, 0], 1, G.pipes); const { g } = this.puffs, was = this.meshes.map(m => m.visible); this.meshes.forEach(m => { m.visible = true; }); g.instanceCount = 1;
    return () => { this.meshes.forEach((m, k) => { m.visible = was[k] && m !== this.crack; }); g.instanceCount = 0; };
  }
  dispose() { this.wave?.drop(); for (const m of this.meshes) { m.geometry.dispose(); m.material.dispose(); } }
  /** Czy kawalki jeszcze leca i cien musi isc za nimi. */
  get flying() { return shared.uWreck.value.some((t, k) => t >= 0 && t < this.rest[k]); }
  /** Pomieszczenie, w ktorym jest punkt: czastki z niego nie wyjda, dopoki stoi dach. */
  cage(x, y) { return this.puffs.cages.findIndex(c => (c.R ? Math.abs(x - c.x) < c.R : x > c.x0 && x < c.x1) && y > c.y0 - 20 && y < c.y1 + 10); }
  /** Zwraca, na ile sekund zwolnic czas, bo dzieje sie cos, co warto zobaczyc. */
  step(S, dt) {
    const { c, was, puffs: p, home, con } = this, M = c.M, W = shared.uWreck.value, X = x => x - (M.span[0] + M.span[1]) / 2 + 0, on = (k, v) => { const n = v && !was[k]; was[k] = v; return n; }, rate = n => n * dt;
    let hold = 0; const slow = s => { hold = Math.max(hold, s); };
    const rbmk = M.fuel === 'rbmk', lid = was.off ||= S[19] > 0.02, ruin = rbmk && lid && S[34] > 0.5 && S[55] > beat.second, blew = S[17] > 0.5, popped = S[31] > 0.5, top = home ? [home.cx, home.y1, 0] : [0, 0, 0];
    const burst = (at, wide, k, o = {}) => {
      p.puff(FIRE, 90 * k, { at, wide, high: wide * 0.4, v: [0, 130, 10], spread: 200, size: 31, life: 1.15, heat: 1 }); p.puff(SMOKE, 60 * k, { at, wide, high: wide * 0.4, v: [10, 110, 0], spread: 130, size: 34, life: 4.2, heat: 0.9 });
      p.puff(SPARK, 80 * k, { at, wide, high: 10, v: [0, 190, 0], spread: 300, size: 1.5, life: 1.7, heat: 1 }); p.puff(CHIP, 90 * k, { at, wide, high: 10, v: [0, 210, 20], spread: 280, size: 2.6, life: 2.6 }); p.puff(STEAM, 36 * k, { at, wide, high: 20, v: [0, 80, 0], spread: 170, size: 30, life: 3 }); this.shake = Math.max(this.shake, o.shake ?? 1);
      if (!this.open) return;
      // Wodor pod golym niebem: krotki klab ognia, duzo kurzu i huk.
      const q = k * air()[0]; this.say('wybuch', 1.1, 0.65); this.say('rumble', 1.4, 150, 0.03, 5); this.say('odlamki', 0.7, 0.8, 1.6); if (base.rich) this.flash = 0.45;
      p.puff(BLAZE, 46 * q, { at, wide: wide * 1.2, high: 40, v: [0, 420, 0], spread: 460, size: 58, life: 1.5, heat: 1 }); p.puff(SMOKE, 50 * q, { at, wide: wide * 1.2, high: 50, v: [20, 420, 0], spread: 360, size: 74, life: 8, heat: 0.5, grow: 2, lift: 2 }); p.puff(DUST, 90 * q, { at, wide: wide * 1.6, high: 40, v: [0, 220, 0], spread: 460, size: 62, life: 6, grow: 1.6, alpha: 0.9 });
    };
    // Wybuchy: kawalki rusza `uWreck`, a czas od zdarzenia liczy sie tu.
    for (let k = 0; k < 5; k++) if (W[k] >= 0) { const t = W[k]; W[k] = Math.min(60, t + dt); for (const f of this.falls) if (f.k === k && f.t > t && f.t <= W[k]) p.puff(DUST, 2.4, { at: f.at, wide: f.size * 0.4, high: 2, v: [0, 9, 0], spread: 30, size: f.size * 0.26, life: 1.5 }); }
    // Pod golym niebem wodor zrywa gore budynku tak, jak w Fukushimie (`bang`), a na stole wystarczy klab ognia.
    const gas = this.open && con && !rbmk, storm = (y, w, ...o) => gas ? bang(this, [con.cx, y, 0], w, con.hw * 0.55) : burst([(con ?? home).cx, y, 0], w, ...o);
    if (on('blew', blew)) { slow(gas ? 16 : 10); if (c.boxed) W[0] = Math.max(W[0], 0); W[1] = 0; this._open(); const b = con ?? home; storm(b.y1 + (c.boxed ? 40 : 10), b.hw * 0.7, 1); }
    if (on('popped', popped && !blew)) { slow(gas ? 15 : 9); W[0] = 0; for (const g of p.cages) if (g.big) g.open = true; if (con) storm(con.y1 + (c.boxed ? 80 : con.hw * 0.5 + 50), con.hw * 0.7, 0.9, { shake: 0.8 }); }
    if (con) { inside(this, S, dt, on, slow); sheltered(this, S, dt); }
    whirled(this, S, dt, on, slow);
    const wild = rbmk && this.open && home; if (wild) this._blast(S, dt, on, slow, lid, ruin);
    else {
    if (on('lid', lid)) { slow(10); const n = rbmk ? 1 : 0.3; if (rbmk) for (const g of p.cages) if (g.big) g.open = true; p.puff(STEAM, 90 * n, { at: top, wide: home.hw * 0.7, high: 8, v: [0, 330, 0], spread: 150, size: 17, life: 2.2 }); p.puff(WATER, 60 * n, { at: top, wide: home.hw * 0.6, high: 4, v: [0, 330, 0], spread: 160, size: 2, life: 1.8 }); if (rbmk) p.puff(SPARK, 60, { at: top, wide: home.hw * 0.6, high: 4, v: [0, 300, 0], spread: 220, size: 1.5, life: 1.4, heat: 1 }); this.shake = Math.max(this.shake, rbmk ? 0.9 : 0.4); }
    if (on('ruin', ruin)) { slow(12); W[0] = W[2] = 0; this._open(); burst([home.cx, home.y1 + 10, 0], home.hw * 0.7, 1.35, { shake: 1.2 }); }
    }
    // Po drugim wybuchu w szybie nie ma juz ani wody, ani calego rdzenia.
    shared.uRuin.value = ruin ? Math.min(1, W[2] / 0.35) : 0; if (ruin) { S[home.at] = 1e6; S[home.at + 3] = 0; S[26] = 0; }
    c.body?.step(S, dt, this, lid, ruin);
    // Dziura w rurze albo rozdarty zbiornik.
    const X0 = this.at ??= [0, 0, 0], torn = S[18] > 0.5 && S[52] + S[53] + S[54] > 0, hole = S[37] > 0.5 || torn;
    if (hole && (S[48] || S[49])) {
      X0[0] = S[48] - M.shift; X0[1] = M.floor - S[49]; const d = [S[50], -S[51]], group = torn && !(S[37] > 0.5) ? G.vessel : G.pipes;
      if (on('hole', true)) { slow(4); const w0 = group === G.vessel ? 26 : 0, q = M.pipes.map(q => ({ w: q.w, d: near(q.pts, X0) })).sort((a, b) => a.d - b.d)[0], r = (q?.w ?? 20) / 2; this.lip = w0 ? 4 : r + 2; this.crack.tear([X0[0] + d[0] * this.lip, X0[1] + d[1] * this.lip, 0], d, w0 || Math.min(11, r * 0.75), group); this.hall = this.cage(X0[0], X0[1]); if (torn) { this.shake = Math.max(this.shake, 0.7); p.puff(STEAM, 70, { at: X0, wide: 20, v: [d[0] * 420, 40, 60], spread: 120, size: 16, life: 2.2, cage: this.hall }); } }
      const k = S[52], z = Math.min(0, shared.uCut.value[group]) - 1, at = [X0[0] + d[0] * (this.lip + 3), X0[1] + d[1] * (this.lip + 3), z], big = torn ? 1.6 : 1;
      if (k > 0.004 && z > -(torn ? home.hw : 14)) {
        if (S[53] > 0) this._steam(S, dt, at, d, k, big);
        if (S[54] > 0) p.puff(WATER, rate(70 * k ** 0.6 * big), { at, wide: 2 * big, v: [d[0] * (90 + 190 * k), d[1] * (90 + 190 * k), 6], spread: 40, size: 1.7, life: 1.7, cage: this.hall });
      }
    }
    if (!hole) this.mist = 0; this._melt(S, dt, slow);
    // Woda w obudowie: babelki z rury zaworu bezpieczenstwa i para znad lustra, gdy wrze nad stopem.
    if (con) {
      const line = Math.min(con.y1, M.floor - S[con.at]), wet = S[con.at] < 1e5 && line > con.y0 + 20, k = S[59], m = this.mouth, z = this.zrzut;
      if (z) this._zrzut(S, z, rate);
      else if (m && k > 0.02) {
        if (wet && m[1] < line - 4) { p.puff(BUBBLE, rate(120 * Math.min(1, k + 0.3)), { at: [m[0], m[1] - 2, -3], wide: 8, high: 3, v: [0, -46, 6], spread: 78, size: 3.6, life: 3, cage: 0, top: line - 1 }); p.puff(STEAM, rate(12), { at: [m[0], line + 4, -8], wide: 34, high: 1, v: [0, 26, 0], spread: 16, size: 11, life: 2.4, cage: 0 }); }
        else p.puff(STEAM, rate(60 * Math.min(1, k + 0.2)), { at: [m[0], m[1], -4], wide: 3, v: [0, -110, 0], spread: 60, size: 9, life: 2, cage: 0 });
      }
      if (S[45] > 0.02 && wet) { const q = S[45] / 0.38; p.puff(BUBBLE, rate(50 * q), { at: [home.cx, this.floor + 14, -8], wide: home.hw * 0.7, high: 4, v: [0, 20, 0], spread: 24, size: 2.8, life: 3, cage: 0, top: line - 1 }); p.puff(STEAM, rate(26 * q), { at: [home.cx, line + 2, -10], wide: home.hw * 1.1, high: 1, v: [0, 70, 0], spread: 40, size: 12, life: 2.6, cage: 0 }); }
    }
    // Dym i ogien po wybuchu trwaja, dopoki gracz nie zacznie od nowa.
    if (this.gas) { wreckage(this, dt); this._bombs(dt, Math.random, air()[0]); }
    else if (blew && con) { const m = [con.cx - 12, con.y1 - 20, -20]; p.puff(SMOKE, rate(10), { at: m, wide: con.hw * 0.42, high: 8, v: [16, 86, -6], spread: 22, size: 30, life: 6.5, heat: 0.12, grow: 1.5 }); p.puff(STEAM, rate(8), { at: m, wide: con.hw * 0.45, high: 8, v: [12, 96, -4], spread: 22, size: 26, life: 5 }); }
    else if (popped && con) p.puff(SMOKE, rate(8), { at: [con.cx, con.y1 + (c.boxed ? 50 : 90), -10], wide: con.hw * 0.4, high: 6, v: [16, 80, -6], spread: 20, size: 26, life: 6, grow: 1.4 });
    if (!wild && (ruin || lid && rbmk && S[34] > 0.5)) {
      const deep = ruin ? 0.64 : 0, m = [home.cx, home.y1 - (home.y1 - home.y0) * deep, -14], gust = 0.75 + 0.25 * Math.sin(S[55] * 2.3) * Math.cos(S[55] * 0.9);
      p.puff(FIRE, rate(ruin ? 40 * gust : 20), { at: m, wide: home.hw * 0.62, high: 8, v: [0, 95, 0], spread: 36, size: 21, life: 1.35, heat: 0.46, alpha: 0.8 }); p.puff(SMOKE, rate(ruin ? 15 : 7), { at: [m[0], home.y1 + 8, -14], wide: home.hw * 0.42, high: 8, v: [16, 130, -6], spread: 26, size: 30, life: 6.5, heat: 0.8, grow: 1.7 }); p.puff(SPARK, rate(14), { at: m, wide: home.hw * 0.5, high: 6, v: [4, 170, 0], spread: 80, size: 1.1, life: 2.2, heat: 1 });
    }
    // Ratunek: diesle dymia, upust obudowy syczy kominem.
    for (const [i, at] of c.stacks) if (S[i.at + 4] > 0.5) p.puff(SMOKE, rate(16), { at, wide: 2, v: [4, 46, -14], spread: 9, size: 8, life: 3.2, cage: this.cage(at[0], at[1]), alpha: 1.2 });
    if (S[62] > 0.5 && con) { const v = c.vent ?? [con.cx + con.hw * 0.5, con.y1 + c.domeRise(con), -20], k = Math.min(1, Math.max(0.12, (S[20] - 1.013) * 1.6)); p.puff(STEAM, rate(22 * k + 4), { at: v, wide: 5, v: [10, 120, -4], spread: 22, size: 10, life: 3.4, grow: 1.8 }); }
    // Trzesienie ziemi i fala z Fukushimy.
    if (on('quake', S[57] > 0)) slow(7.5); if (S[57] > 0) this.shake = Math.max(this.shake, 0.55 * Math.min(1, S[57]));
    if (this.wave) { const t = S[58]; this.wave.visible = t > 0 && t < 24; this.wave.material.uniforms.uWave.value = t; if (on('wave', t > 0)) slow(13); const b = c.base, f = b.x1 - 520 * t + 60 + (this.open ? 2400 * Math.max(0, 1 - t / 2.6) ** 2 : 0); if (t > 0 && f > b.x0 + 150) p.puff(WATER, rate(150), { at: [f, 90, (b.z0 + b.z1) / 2], wide: 30, high: 14, deep: (b.z1 - b.z0) * 0.48, v: [-260, 90, 0], spread: 100, size: 2.6, life: 1.1 }); }
    // Swiatla gasna razem z siecia, a wracaja, gdy ruszy diesel.
    const goal = S[38] > 0.5 ? 0.05 : 1; this.lamps += (goal - this.lamps) * Math.min(1, dt * 5); const l = this.lamps, set = (u, v, k) => u.value.setRGB(...v).multiplyScalar(k); const dom = Math.max(base.dom, 0.4 * shared.uJasno.value); shared.uLamps.value = l * base.lamps * (1 + 1.1 * dom);
    // Lampa nad stolem tez przygasa: w ciemnej elektrowni widac kazda lampke i kazdy zar. Slonca awaria nie gasi.
    set(shared.uSunC, base.sun, base.table ? 0.30 + 0.70 * l : 1); set(shared.uFill, base.fill, base.table ? 0.55 + 0.45 * l : 1); set(shared.uAmb, base.amb, (base.table ? 0.45 + 0.55 * l : 1) * (1 + 0.55 * dom)); shared.uAir.value.setRGB(...(base.table ? [1, 1, 1] : base.sun.map((v, i) => 0.17 * v + 0.9 * base.fill[i])));
    this.shake *= Math.exp(-dt * 1.7); this._glow(S, W, ruin, dt); this._after(W, dt);
    p.step(dt); return hold;
  }
  /**
   * Para z dziury, tym wiecej, im wiekszy wydatek `S[22]` (kg/s). Przy samej rurze jest gesty strumien, dalej klebi sie i rozchodzi pod dachem,
   * a z kazda sekunda siega nizej i dalej. Gdy jest jej duzo, wentylatory na dachu wyrzucaja ja na dwor i stoi nad hala jak nad kotlem.
   */
  _steam(S, dt, at, d, k, big) {
    const p = this.puffs, c = p.cages[this.hall], [many, size, most] = air(), n = q => q * many * dt * Math.min(1, Math.max(0, 1.7 - 2.3 * p.n / most)), q = Math.min(1.2, S[22] > 1 ? (S[22] / 700) ** 0.5 : 0.35 * k), r = p.r, v = 170 + 330 * k; this.mist += (Math.min(1, q) - this.mist) * (1 - Math.exp(-dt * (0.05 + 0.17 * q))); const m = this.mist;
    p.puff(STEAM, n(60 * k ** 0.6 * big + 90 * q), { at, wide: (2 + 4 * q) * big, v: [d[0] * v, d[1] * v, 8], spread: 26 + 44 * q, size: (6 + 8 * q) * size, grow: 2, life: 0.6 + 0.5 * q, cage: this.hall, alpha: 2.2 });
    const f = 36 + 50 * q, A = [at[0] + d[0] * f, at[1] + d[1] * f, at[2] - 10]; p.puff(STEAM, n(14 + 62 * q), { at: A, wide: 10 + 30 * q, v: [d[0] * v * 0.6, d[1] * v * 0.6, 0], spread: 40 + 190 * q, size: (12 + 20 * q) * size, grow: 1.4 + 0.5 * q, life: 1.8 + 2.6 * q, cage: this.hall, alpha: 1.9 });
    if (!c) { p.puff(STEAM, n(34 * q), { at: A, wide: 14 + 20 * q, v: [d[0] * 60, 60, 0], spread: 40, size: (16 + 18 * q) * size, grow: 2.4, life: 4 + 4 * q, lift: 2.4, alpha: 1.6 }); return; }
    if (c.open || q < 0.12) return; const H = c.y1 - c.y0, x0 = c.R ? c.x - c.R * 0.8 : c.x0 + 30, x1 = c.R ? c.x + c.R * 0.8 : c.x1 - 30, D = (c.R ?? c.D) * 0.75, far = 90 + 760 * m, lo = Math.max(x0, at[0] - far), hi = Math.max(lo + 1, Math.min(x1, at[0] + far));
    for (let i = Math.floor(n(18 + 60 * m) * Math.min(1, 4 * m) + r()); i > 0; i--) { const x = lo + (hi - lo) * r(), e = x - at[0], near = Math.max(0, 1 - Math.abs(e) / far); p.puff(STEAM, 1, { at: [x, c.y1 - 30 - (0.1 + 0.62 * m) * H * r() ** 1.7 * (0.4 + 0.6 * near), (r() * 2 - 1) * D], v: [Math.sign(e) * 46, 4, 0], spread: 30, size: (36 + 30 * m) * size, grow: 0.6, lift: 0.2, life: 5.5, cage: this.hall, alpha: 1.6 + 0.5 * near }); }
    const out = Math.max(0, m - 0.1) / 0.9; if (out > 0) for (const o of c.fans ?? []) { const near = Math.max(0, 1 - Math.abs(o[0] - at[0]) / (160 + 900 * out)); if (near > 0) p.puff(STEAM, n(15 * near ** 0.7 * (0.4 + out)), { at: o, wide: 5, high: 2, v: [8, 100 + 130 * out * near, 0], spread: 22, size: (14 + 16 * out * near) * size, grow: 2.3, lift: 1.6 + 1.6 * out, life: 4 + 5 * out, alpha: 1.9 }); }
  }
  /**
   * Czarnobyl pod golym niebem. Najpierw para zrywa pokrywe i dach nad nia, po ponad dwoch sekundach drugi wybuch rozrywa hale:
   * kula ognia, fala, odlamki ze smugami, a potem palacy sie grafit, slup dymu i male pozary na dachach i ziemi.
   */
  _blast(S, dt, on, slow, lid, ruin) {
    const { c, puffs: p, home } = this, W = shared.uWreck.value, U = c.M.unit, x = home.cx, top = home.y1 + 30, t = S[55], r = this.luck ??= random(5), rate = n => n * dt, [k, big] = air();
    // Zanim ruszy pokrywa, moc skacze ponad stukrotnie: budynek drzy, a przez podloge hali wali para.
    if (!lid) { const e = Math.min(1, Math.max(0, S[1] - 1.5) / 9); this.fear = e > 0 ? (this.fear ?? 0) + dt : 0; if (e > 0) { this.shake = Math.max(this.shake, 0.32 * e); if (on('fear', true)) { this.say('rumble', 0.9, 90, 2.2, 5); this.say('jek_stali', 0.5, 0.7); } p.puff(STEAM, rate(46 * e), { at: [x, home.y1 + 24, 0], wide: home.hw * 0.8, high: 4, v: [0, 170, 0], spread: 70, size: 13, life: 1.6 }); } return; }
    if (on('lid', true)) {
      slow(14); W[3] = 0; for (const g of p.cages) if (g.big) g.open = true; this.shake = 1; this.say('para', 1, 0.6); this.say('pekniecie', 1, 0.5); this.say('wybuch', 0.55, 0.8); this.say('rumble', 1.2, 130, 0.05, 3);
      p.puff(STEAM, 90 * k, { at: [x, top, 0], wide: home.hw, high: 12, v: [0, 700, 0], spread: 420, size: 40 * big, life: 3 }); p.puff(WATER, 90 * k, { at: [x, top, 0], wide: home.hw * 0.7, high: 6, v: [0, 620, 0], spread: 260, size: 3, life: 2.4 }); p.puff(SPARK, 90 * k, { at: [x, top, 0], wide: home.hw * 0.7, high: 6, v: [0, 620, 0], spread: 330, size: 2, life: 1.8, heat: 1 });
      p.puff(DUST, 60 * k, { at: [x, c.top ?? home.y1 + 180, 0], wide: home.hw * 1.3, high: 10, v: [0, 160, 0], spread: 260, size: 34, life: 3.4 });
    }
    // Para z tysiaca siedmiuset rozerwanych kanalow bije w niebo, az do drugiego wybuchu.
    if (!ruin && t < beat.second + 0.3) { const e = Math.exp(-0.5 * t); p.puff(STEAM, rate(230 * e * k), { at: [x, top, 0], wide: home.hw * 0.8, high: 14, v: [0, 1500 * e, 0], spread: 260, size: 34 * big, life: 3.6, grow: 1.5 }); p.puff(FIRE, rate(40 * k), { at: [x, top - 20, 0], wide: home.hw * 0.7, high: 10, v: [0, 160, 0], spread: 90, size: 20, life: 0.8, heat: 0.7 }); }
    if (on('ruin', ruin)) this._second(slow, k, big, r);
    if (!ruin) return;
    const s = W[2], deep = [x, home.y0 + (home.y1 - home.y0) * 0.36, -14], gust = 0.75 + 0.25 * Math.sin(s * 2.3) * Math.cos(s * 0.9);
    // Trzon ognia pod kula, potem juz tylko palacy sie grafit w szybie.
    if (s < 2) p.puff(BLAZE, rate(110 * k * (1 - s / 2)), { at: [x, top, 0], wide: home.hw * 0.8, high: 20, v: [0, 760, 0], spread: 260, size: 56 * big, life: 1.9, heat: 0.95 });
    p.puff(FIRE, rate(34 * gust * k), { at: deep, wide: home.hw * 0.6, high: 10, v: [0, 150, 0], spread: 50, size: 30 * big, life: 1.5, heat: 0.5, alpha: 0.85 }); p.puff(BLAZE, rate(46 * gust * k), { at: [x, home.y1 - 6, 0], wide: home.hw * 0.72, high: 8, v: [14, 285 * gust, 0], spread: 52, size: 35 * big, life: 1.4, heat: 1.2, grow: 0.9 });
    p.puff(SPARK, rate(26 * k), { at: [x, home.y1, 0], wide: home.hw * 0.6, high: 6, v: [20, 330, 0], spread: 130, size: 1.5, life: 3.2, heat: 1 });
    p.puff(SMOKE, rate((s < 6 ? 24 : 15) * Math.sqrt(k)), { at: [x, home.y1 + 14, -10], wide: home.hw * 0.8, high: 20, v: [20, 340, -10], spread: 84, size: 66 * big, life: 17, heat: 0.6, grow: 3, lift: 3.6, alpha: 1.25 });
    p.puff(GLOW, rate(3), { at: [x, home.y1 + 120, 0], wide: 50, high: 60, v: [0, 20, 0], size: 620, life: 1.6, heat: 1, alpha: 1.1 });
    // Swiadkowie widzieli nad ruina bladoniebieski slup zjonizowanego powietrza.
    if (s > 2.5) p.puff(GLOW, rate(9 * k), { at: [x, home.y1 + 330, 0], wide: 26, high: 300, v: [0, 60, 0], size: 95, life: 1.5, heat: 0, alpha: 0.30 });
    this._bombs(dt, r, k); for (const f of this.fires) { f.t += dt; const e = Math.min(1, f.t / 1.5) * (0.8 + 0.2 * Math.sin(f.t * 3 + f.at[0])); p.puff(BLAZE, rate(15 * e * k), { at: f.at, wide: f.size * 0.45, high: 2, deep: f.size * 0.45, v: [7, 40 + f.size, 0], spread: 12, size: f.size * 0.6, life: 0.95, heat: 0.92, grow: 0.4, lift: 0.7 }); p.puff(SMOKE, rate(4.2 * e * k), { at: [f.at[0], f.at[1] + f.size, f.at[2]], wide: f.size * 0.4, high: 4, v: [14, 110, 0], spread: 10, size: f.size * 0.7, life: 7, heat: 0.2, grow: 3.2, lift: 2.2, alpha: 0.55 }); }
    this.say('ogien', Math.min(0.5, s * 0.1));
  }
  /** Drugi, najwiekszy wybuch: kula ognia nad dachem, fala z kurzem po ziemi i odlamki, ktore ciagna za soba dym. */
  _second(slow, k, big, r) {
    const { c, puffs: p, home } = this, W = shared.uWreck.value, x = home.cx, top = home.y1 + 40, h = c.houses.find(q => q.big), hall = c.houses.find(q => q.kind === 'hall');
    slow(16); W[0] = W[2] = 0; this._open(); this.shake = 1.9; this.flash = base.rich ? 1 : 0; this.shock = 0; this.say('wybuch', 1.4, 0.5); this.say('wybuch', 0.8, 0.85, 0.05); this.say('rumble', 2.4, 160, 0.03, 9); this.say('odlamki', 0.9, 0.7, 1.4); this.say('odlamki', 0.6, 0.9, 3.4); this.say('alarm', 0.22, 1, 5);
    p.puff(BLAZE, 130 * k, { at: [x, top + 60, 0], wide: home.hw * 0.9, high: 90, v: [0, 700, 0], spread: 680, size: 84 * big, life: 2.6, heat: 1.1 });
    p.puff(BLAZE, 60 * k, { at: [x, top, 0], wide: (h.x1 - h.x0) * 0.4, high: 30, deep: h.D * 0.9, v: [0, 160, 0], spread: 760, size: 52 * big, life: 1.1, heat: 1 });
    p.puff(SMOKE, 110 * k, { at: [x, top + 90, 0], wide: home.hw * 0.8, high: 100, v: [30, 760, 0], spread: 460, size: 98 * big, life: 11, heat: 1, grow: 1.7, lift: 3.2 });
    p.puff(SMOKE, 50 * k, { at: [x, top, 0], wide: home.hw, high: 40, v: [0, 200, 0], spread: 620, size: 52 * big, life: 5, heat: 0.7 }); p.puff(STEAM, 50 * k, { at: [x, top, 0], wide: home.hw, high: 30, v: [0, 500, 0], spread: 560, size: 46 * big, life: 4, heat: 0.4 });
    p.puff(SPARK, 330 * k, { at: [x, top, 0], wide: home.hw * 0.7, high: 20, v: [0, 760, 0], spread: 1000, size: 2.6, life: 2.8, heat: 1 }); p.puff(CHIP, 300 * k, { at: [x, top, 0], wide: home.hw * 0.9, high: 20, v: [0, 620, 0], spread: 760, size: 4.2, life: 5 });
    // Kurz: fala idzie od scian po ziemi, a z dachow i gzymsow sypie sie wszystko.
    for (let i = 0, n = 150 * k; i < n; i++) { const a = r() * TAU, e = [Math.cos(a), Math.sin(a)], q = Math.min(Math.abs((h.x1 - h.x0) * 0.5 / (e[0] || 1e-3)), Math.abs(h.D / (e[1] || 1e-3))) + 14, v = 420 + 900 * r(), X = (h.x0 + h.x1) / 2 + e[0] * q, Z = e[1] * q; if (hall && X > hall.x0 - 10 && X < hall.x1 + 10 && Math.abs(Z) < hall.D + 10) continue; p.puff(DUST, 1, { at: [X, 12 + 30 * r(), Z], v: [e[0] * v, 40, e[1] * v], spread: 60, size: 34 * big, life: 5.5, grow: 1.8, alpha: 0.8 }); }
    if (hall) p.puff(DUST, 60 * k, { at: [(hall.x0 + hall.x1) / 2, hall.top + 8, 0], wide: (hall.x1 - hall.x0) * 0.5, high: 6, deep: hall.D, v: [180, 60, 0], spread: 120, size: 26, life: 4 });
    // Odlamki, za ktorymi ciagnie sie dym: rozzarzony grafit i kawalki kanalow z paliwem.
    this.bombs = []; const g = c.M.unit; for (let i = 0; i < 8 + 22 * air()[0]; i++) { const a = r() * TAU, f = (3 + 17 * r() ** 1.3) * g, u = (13 + 25 * r()) * g; this.bombs.push({ p: [x + (r() - 0.5) * home.hw, top + 20, (r() - 0.5) * home.hw], v: [Math.cos(a) * f, u, Math.sin(a) * f], t: 0, size: 5 + 6 * r(), hits: 0, due: r() * 0.05 }); }
    // Naprawde plonelo ponad piec miejsc na dachach sasiednich budynkow, przede wszystkim maszynowni.
    this.fires = []; if (hall) for (const [u, v, s] of [[0.10, 0.35, 34], [0.26, -0.45, 26], [0.38, 0.62, 20], [0.62, 0.05, 28], [0.84, -0.4, 18]]) this.fires.push({ at: [hall.x0 + (hall.x1 - hall.x0) * u, hall.top + 6, hall.D * v], size: s, t: -1 - 2 * r() });
    for (const [u, v, s] of [[0.10, 0.6, 24], [0.86, 0.75, 22]]) this.fires.push({ at: [h.x0 + (h.x1 - h.x0) * u, this.c.M.floor && (h.levels[0]?.y ?? 460) + 6, h.D * v * 0.8], size: s, t: -0.5 });
  }
  /** Odlamki licza sie jeden po drugim: leca, dymia, odbijaja sie od dachu i ziemi, a czesc zapala to, na co spadla. */
  _bombs(dt, r, k) {
    const { c, puffs: p } = this, g = 9.81 * c.M.unit;
    this.bombs = this.bombs.filter(b => {
      b.t += dt; b.v[1] -= g * dt; for (let i = 0; i < 3; i++) b.p[i] += b.v[i] * dt; const [x, y, z] = b.p, h = c.houses.find(q => !q.big && x > q.x0 && x < q.x1 && Math.abs(z) < q.D), low = h && y > h.top - 40 ? h.top + 2 : 2;
      b.due -= dt; while (b.due < 0) { b.due += 0.045 / Math.sqrt(air()[0]); const w = Math.max(0.15, 1 - b.t / 7); p.puff(SMOKE, 1, { at: b.p, wide: 2, v: b.v.map(v => v * 0.12), spread: 10, size: b.size * 1.5, life: 2.1 * w + 0.4, heat: b.cold ? 0.15 : 1, grow: 2.4, alpha: 0.85 * w }); if (!b.cold) p.puff(FIRE, 1, { at: b.p, wide: 1, v: b.v.map(v => v * 0.6), spread: 6, size: b.size * 1.5, life: 0.26, heat: 0.9 }); }
      if (y > low || b.v[1] > 0) return true;
      b.p[1] = low; b.hits++; p.puff(DUST, 5 * k, { at: b.p, wide: 6, high: 2, v: [b.v[0] * 0.15, 60, b.v[2] * 0.15], spread: 70, size: b.size * 2.4, life: 2.4 }); if (b.cold) return false; p.puff(SPARK, 14 * k, { at: b.p, wide: 3, high: 1, v: [b.v[0] * 0.2, 130, b.v[2] * 0.2], spread: 150, size: 1.6, life: 0.9, heat: 1 });
      if (b.hits < 3 && Math.abs(b.v[1]) > 90) { b.v[1] *= -0.30; b.v[0] *= 0.42; b.v[2] *= 0.42; return true; }
      if (this.fires.length < 6 + 11 * air()[0]) this.fires.push({ at: [...b.p], size: 8 + b.size, t: 0 }); return false;
    });
  }
  /** Blysk, banka sprezonego powietrza, sadza na scianach i wypalona trawa. */
  _after(W, dt) {
    const { home, c } = this, U = c.M.unit, f = this.flash *= Math.exp(-dt * 7.5), s = this.open && c.M.fuel === 'rbmk' ? W[2] : -1, q = this.wall; shared.uFlash.value.setRGB(3.4 * f, 2.3 * f, 1.25 * f);
    if (q) { if (this.shock >= 0) this.shock += dt; q.visible = this.shock >= 0 && this.shock < 0.7 && base.rich; if (q.visible) { q.material.uniforms.uAge.value = this.shock / 0.7; q.material.uniforms.uBall.value.set(home.cx, home.y1 * 0.6, 0, 120 + 6200 * this.shock); } }
    const k = s >= 0 ? Math.min(1, s / 3) : 0; if (this.gas) shared.uBurn.value.set(this.gas.at[0], this.gas.at[1] + 30, 330, 0.55 * Math.min(1, this.gas.t / 3)); else shared.uBurn.value.set(home?.cx ?? 0, (home?.y1 ?? 0) + 60, 520, 0.95 * k); this.scorch = [(home?.cx ?? 0) / U, 0, 44, 0.9 * k];
  }
  /** Zdarzenie dla strony: dzwiek o tej nazwie. */
  say(...a) { if (this.heard.length < 40) this.heard.push(a); }
  /** Wybuch otwiera pomieszczenia: dym idzie w niebo. */
  _open() { this.puffs.cages.forEach((g, k) => { if (g.big || this.con && k === 0) g.open = true; }); }
  _melt(S, dt, slow) {
    const { melt, pit: home, puffs: p, was, tub } = this; if (!melt) return;
    const slag = S[41], T = S[42], fallen = S[33] > 0.5, t = S[44], U = melt.material.uniforms, rc = Math.max(home.r - 11, 4);
    melt.visible = slag > 0.004; if (!melt.visible) return;
    const left = fallen ? Math.max(0, 1 - t / POUR) ** 1.5 : 1, k = fallen && t < POUR ? Math.sqrt(Math.min(1, 1.15 - t / POUR)) : 0, grown = Math.sqrt(Math.min(1, Math.max(0.12, t / POUR)));
    U.uMelt.value.set(T, slag ** 0.6 * Math.min(rc, 60) * 0.85 * left, k, Math.min(1, t / 0.35)); U.uHeap.value.set(fallen ? home.hw * 0.84 * (0.5 + 0.5 * slag) * grown : 0, (9 + 15 * slag) * grown, 0, 0);
    // W misie stop rozlewa sie cienka warstwa po calym dnie.
    if (fallen && this.dish) U.uHeap.value.set((this.dish.R - 13) * (0.25 + 0.75 * S[78]) * grown, (9 + 7 * slag) * grown, 0, 0);
    if (fallen && !was.fallen) { slow(9); p.puff(SPARK, 40, { at: [home.cx, home.y0 - 6, -2], wide: 8, v: [0, -60, 10], spread: 120, size: 1.4, life: 0.9, heat: 1, cage: this.con ? 0 : -1 }); }
    was.fallen = fallen; const cage = this.con || tub ? 0 : -1, z = Math.min(0, shared.uCut.value[tub ? G.vessel : G.containment]) - 2;
    if (!fallen) { this.fell = 0; return; }
    const line = this.con ? this.c.M.floor - S[this.con.at] : tub?.line ?? 0, wet = !!tub || this.con && S[this.con.at] < 1e5 && line > this.floor + 4, hit = [home.cx, wet ? line : this.floor + 8, z];
    // Kazda wieksza porcja stopu zamienia wode w pare w ulamku sekundy; na suchym betonie tylko sie rozpryskuje.
    for (const [at, k] of SPLASH) if (this.fell <= at && t > at && t < POUR + 1) {
      p.puff(SPARK, (wet ? 46 : 30) * k, { at: hit, wide: home.hw * 0.2, high: 3, v: [0, 150 * k, 0], spread: 230 * k, size: 1.7, life: 1.3, heat: 1, cage });
      if (wet) { p.puff(STEAM, 46 * k, { at: hit, wide: home.hw * 0.45, high: 4, v: [0, 170 * k, 0], spread: 150 * k, size: 15, life: 2.2, cage, heat: 0.35 }); p.puff(WATER, 40 * k, { at: hit, wide: home.hw * 0.4, high: 2, v: [0, 200 * k, 0], spread: 170 * k, size: 2, life: 1.4, cage }); p.puff(FIRE, 10 * k, { at: hit, wide: home.hw * 0.2, high: 4, v: [0, 60, 0], spread: 90, size: 13, life: 0.6, heat: 1, cage }); }
      this.shake = Math.max(this.shake, 0.45 * k);
    }
    this.fell = t; if (t < POUR) p.puff(SPARK, dt * 40, { at: [home.cx, home.y0 - 8, z], wide: 5, v: [0, -110, 0], spread: 50, size: 1.4, life: 0.8, heat: 1, cage });
    const hot = Math.min(1, Math.max(0, (T - 900) / 1500)); if (hot > 0) { p.puff(SMOKE, dt * 5 * hot, { at: [home.cx, Math.max(hit[1], this.floor + 22), z - 6], wide: home.hw * 0.4, high: 3, v: [0, 44, 0], spread: 14, size: 11, life: 3, heat: 0.5, cage, alpha: 0.7 }); if (!wet) p.puff(SPARK, dt * 7 * hot, { at: [home.cx, this.floor + 18, z], wide: home.hw * 0.4, high: 3, v: [0, 110, 0], spread: 60, size: 1.1, life: 1.1, heat: 1, cage }); }
  }
  /** Jedno swiatlo od ognia albo stopu; rosnie i gasnie lagodnie, zeby w goglach nic nie blyskalo. */
  _glow(S, W, ruin, dt) {
    const F = shared.uFire.value, C = shared.uFireC.value, { home, con } = this, blast = Math.max(...[0, 1, 2].map(k => W[k] >= 0 && W[k] < 2.4 ? Math.sin(Math.min(1, W[k] / 0.25) * Math.PI / 2) * (1 - W[k] / 2.4) ** 2 : 0)), flick = 0.86 + 0.14 * Math.sin(shared.uTime.value * 9.1) * Math.sin(shared.uTime.value * 5.3);
    let goal = 0, box = 0, fast = 9;
    if (this.open && this.c.M.fuel === 'rbmk' && this.was.lid) {
      // Pod golym niebem ogien oswietla cala okolice; w goglach jasnosc rosnie wolno i slabiej.
      const s = W[2], e = s >= 0 ? Math.min(1, s / 0.05) * Math.exp(-1.15 * s) : 0, f = W[3] >= 0 ? Math.min(1, W[3] / 0.2) : 0; fast = base.rich ? 34 : 4;
      F.set(home.cx, home.y1 + 40 + 330 * e, 10, 1500 + 1900 * e); goal = s >= 0 ? (base.rich ? 7 : 1.2) * e + 2.6 * Math.min(1, s) * flick : 0.9 * f * flick;
    }
    else if (this.gas && this.gas.t < 2.4) { const e = Math.min(1, this.gas.t / 0.05) * Math.exp(-1.7 * this.gas.t); fast = base.rich ? 34 : 4; F.set(con.cx, this.gas.at[1] + 40 + 260 * e, 20, 900 + 1300 * e); goal = (base.rich ? 5.5 : 1.2) * e; }
    else if (this.flare > 0.02 && con) { F.set(con.cx, con.y1 - 120, 0, con.hw * 1.6); goal = 3 * this.flare; box = con.hw; }
    else if (blast > 0.02 && con) { F.set(con.cx, con.y1 + 50, 20, 480); goal = 2.4 * blast; } else if (ruin || this.was.lid && S[34] > 0.5) { F.set(home.cx, ruin ? home.cy - 10 : home.y1 + 6, 10, ruin ? 330 : 380); goal = (0.8 + 1.2 * blast) * flick; }
    else if (S[33] > 0.5) { const hot = Math.max(0, (S[42] - 800) / 1700); F.set(home.cx, this.floor + 34, 8, 210); goal = S[44] < POUR ? 2.2 * flick : 1.3 * hot; box = con ? con.hw : 0; }
    else if (S[41] > 0.02) { F.set(home.cx, home.y0 + 40, 6, 130); goal = 1.1 * Math.min(1, S[41] * 3) * Math.max(0, (S[42] - 800) / 1700); box = home.hw; }
    else { const q = burning(this, S); if (q) { F.set(...q.at, q.far); goal = q.k; } }
    this.heat += (goal - this.heat) * Math.min(1, dt * fast); if (this.heat < 0.004) F.w = 0; C.setRGB(1.0, 0.36, 0.09).multiplyScalar(this.heat); shared.uFireIn.value.set(home?.cx ?? 0, box || 1e5);
  }
  /** Przesuniecie samej makiety przy wstrzasie: najwyzej kilka jednostek rysunku, czyli pare milimetrow stolu. */
  sway(to) { const t = shared.uTime.value, a = this.shake > 0.01 ? (this.open ? 0.9 : 3.2) * Math.min(1.2, this.shake) : 0; to.set(a * Math.sin(t * 61) * Math.cos(t * 17), a * 0.5 * Math.abs(Math.sin(t * 47)), a * 0.7 * Math.sin(t * 53 + 1)); }
}
const near = (pts, p) => { let d = 1e9; for (let k = 0; k + 1 < pts.length; k++) { const a = pts[k], b = pts[k + 1], L = (b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2 || 1, t = Math.max(0, Math.min(1, ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / L)); d = Math.min(d, Math.hypot(a[0] + (b[0] - a[0]) * t - p[0], a[1] + (b[1] - a[1]) * t - p[1])); } return d; };
