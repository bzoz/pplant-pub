// Wyposazenie obudowy w widoku z zewnatrz: natrysk pod kopula, plytki na scianach, misa pod reaktorem i zbiornik na dachu,
// a do tego turbina rozerwana przez wlasny wirnik. Ksztalty ida za rysunkiem z gry (`src/scene_shelter.rs`, `src/scene_wet.rs`).
import * as THREE from 'three';
import { Shader } from './tier.js';
import { LIGHT, FINISH, shared, base as light } from './look.js';
import { GROUP as G, TEX, TAU, paint, w, half, ring, path } from './solid.js';
import { HEAD, own } from './fluid.js';
import { random } from './site.js';
import { EMBER, WRECK, air } from './havoc.js';

const T = 16, STEAM = 0, SMOKE = 1, FIRE = 2, SPARK = 4, CHIP = 6, DUST = 7, BLAZE = 9;
/** Co naprawde stoi w tej obudowie: plytki nie maja sensu w azocie BWR, a reaktor gazowy, okret i basen nie maja tego wcale. */
export const kit = (M, i = M.find('containment')) => { const k = i?.kit; return !k || M.hull || M.gas || M.open || M.engine ? {} : { spray: k.spray, plates: k.plates && M.primary, dish: k.dish, roof: k.roof }; };
/** Misa: srodek, promien dna i podloga. Miesci sie przed sciana oslonowa. */
export function tray(M) {
  const con = M.find('containment'), v = con && kit(M).dish && M.all('vessel').find(v => v.cx > con.x0 && v.cx < con.x1 && v.y0 > con.y0); if (!v || v.y0 - con.y0 - T < 34) return null;
  return { x: v.cx, R: Math.min(1.7 * v.hw, v.hw + 36, con.hw - Math.abs(v.cx - con.cx) - 34), y: con.y0 + T };
}
/** Zbiornik na dachu: na kopule albo na dachu budynku, w ktorym stoi obudowa. */
function pond(c, i) {
  const up = c.domeRise(i), h = c.houses.find(h => i.cx > h.x0 && i.cx < h.x1 && h.top > i.y1), top = h ? h.top + 6 : i.y1 + up; let R = Math.min(0.44 * i.hw, 150); if (h) R = Math.min(R, h.D * 0.7, i.cx - h.x0 - 20, h.x1 - i.cx - 20);
  return { x: i.cx, R, y: top + (h ? 10 : 8), H: Math.max(54, R * 0.55), h, up };
}
/** Rura po lagodnym luku przez te punkty; `path` umie tylko kolanka pod katem prostym. */
function bent(pts) {
  const q = new THREE.CatmullRomCurve3(pts.map(v => new THREE.Vector3(...v)), false, 'centripetal'), n = Math.round(q.getLength() / 14), p = [], t = [], s = []; let sum = 0;
  for (let k = 0; k <= n; k++) { const a = q.getPointAt(k / n), b = q.getTangentAt(k / n); if (k) sum += Math.hypot(...p.at(-1).map((v, j) => v - a.getComponent(j))); p.push(a.toArray()); t.push(b.toArray()); s.push(sum); }
  return { p, t, s, length: sum, flat: sum };
}
/** Cztery liczby stanu obok siebie, bo woda czyta je jednym odczytem. */
function four(c, f) { while (c.drives.length % 4) c.drive(() => 0); const at = c.free + c.drives.length; for (let k = 0; k < 4; k++) c.drive(S => f(S)[k]); return at; }

const P = {
  tank: paint(0xc9d2d6, { rough: 0.42, metal: 0.25, tex: TEX.steel }), blue: paint(0x2f6ea8, { rough: 0.45, metal: 0.1 }), copper: paint(0xb8703c, { rough: 0.32, metal: 0.85, tex: TEX.steel }), pipe: paint(0x9fb4bd, { rough: 0.36, metal: 0.6, tex: TEX.steel }), case: paint(0x76828b, { rough: 0.45, metal: 0.55, tex: TEX.steel }),
  brick: paint(0x8d5a41, { rough: 0.92, tex: TEX.brick }), steel: paint(0x8f979d, { rough: 0.42, metal: 0.75, tex: TEX.steel }), concrete: paint(0xaaa79f, { rough: 0.88, tex: TEX.concrete }), rail: paint(0xe3b53a, { rough: 0.5 }), red: paint(0xb5301f, { rough: 0.45 }),
};

/** Nieruchome czesci wyposazenia. Wolane z budowy obudowy. */
export function equip(c, i) {
  const s = c.s, k = kit(c.M, i), g = G.containment, R = i.hw - T, H = i.y1 - i.y0, up = c.domeRise(i), r = random(31), f = p => w(p, g);
  const E = c.shelter = { con: i, R, hot: [] };
  // Wysokosc wnetrza kopuly na promieniu `q`.
  const roof = q => i.y0 + H - 40 + (up + 40 - T) * Math.sqrt(Math.max(0, 1 - (q / R) ** 2.33));
  if (k.spray) {
    const rows = c.boxed ? [0.42, 0.76] : [0.36, 0.62, 0.84], a = -2.45, x = Math.cos(a), z = Math.sin(a); E.rain = { y: 1e6 };
    rows.forEach((q, n) => {
      const e = R * q, y = Math.min(roof(e) - 16, c.boxed ? i.y1 - 6 : 1e6); E.rain.y = Math.min(E.rain.y, y - 8);
      s.revolve(Array.from({ length: 8 }, (_, j) => [e + 3 * Math.cos(TAU * j / 8), 3 * Math.sin(TAU * j / 8)]), f(P.pipe), { o: [i.cx, y, 0], n: 64, crease: 60 });
      const m = Math.round(TAU * e / 34); for (let j = 0; j < m; j++) { const b = TAU * (j + 0.5) / m, p = [i.cx + e * Math.cos(b), y, e * Math.sin(b)]; s.cyl([p[0], y - 2, p[2]], [p[0], y - 9, p[2]], 1.6, f(P.steel), { r1: 4.2, n: 7 }); }
      // Wieszaki do kopuly i rura, ktora laczy kregi.
      for (let j = 0; j < 6; j++) { const b = TAU * (j + 0.2) / 6; s.bar([i.cx + e * Math.cos(b), y + 2, e * Math.sin(b)], [i.cx + e * Math.cos(b), Math.min(y + 20, roof(e) + 1), e * Math.sin(b)], 1.4, f(P.steel)); }
      if (n) { const b = R * rows[n - 1], h = Math.min(roof(b) - 16, c.boxed ? i.y1 - 6 : 1e6); s.cyl([i.cx + b * x, h, b * z], [i.cx + e * x, y, e * z], 2.6, f(P.pipe), { n: 8 }); }
    });
    const e = R * rows.at(-1), y = Math.min(roof(e) - 16, c.boxed ? i.y1 - 6 : 1e6), q = R - 9, foot = i.y0 + T + H * 0.16;
    s.tube(path([[i.cx + e * x, y, e * z], [i.cx + q * x, y, q * z], [i.cx + q * x, foot, q * z], [i.cx + (R + 6) * x, foot, (R + 6) * z]], 14, { step: 40 }), 5, f(P.pipe), { n: 14 });
    for (let j = 1; j < 5; j++) { const h = foot + (y - foot) * j / 5; s.box([i.cx + (q + 1) * x - 8, h - 2, (q + 1) * z - 8], [i.cx + (q + 1) * x + 8, h + 2, (q + 1) * z + 8], f(P.steel)); }
  }
  if (k.plates) {
    // Skrzynki otwarte od dolu i z gory: goracy gaz sam ciagnie przez nie powietrze.
    const at = []; for (const [n, q] of [0.27, 0.45, 0.63].entries()) for (const a of n === 1 ? [-0.35, -1.05, -2.0, -2.8] : [-0.15, -0.75, -1.4, -2.05 - 0.3, -2.98]) at.push([i.y1 - q * H + (n === 1 ? 34 : 0), a]);
    for (const [y, a] of at) {
      const x = Math.cos(a), z = Math.sin(a), q = R - 13, o = [i.cx + q * x, y, q * z], p = (u, v, d) => [o[0] - z * u - x * d, o[1] + v, o[2] + x * u - z * d], bar = (A, B, t, h, l) => s.bar(p(...A), p(...B), t, l, h);
      bar([-15, 0, 0], [-15, 38, 0], 2, 18, f(P.case)); bar([15, 0, 0], [15, 38, 0], 2, 18, f(P.case)); s.bar(p(-15, 37, 0), p(15, 37, 0), 18, f(P.case), 2.4); s.bar(p(-15, 19, -8), p(15, 19, -8), 2, f(P.case), 38); s.bar(p(-15, 4, 8), p(15, 4, 8), 1.6, f(P.rail), 6);
      s.bar(p(0, 30, -8), p(0, 30, -14), 4, f(P.steel)); s.bar(p(0, 6, -8), p(0, 6, -14), 4, f(P.steel));
      for (let n = 0; n < 5; n++) E.hot.push([...p(-10 + 5 * n, 18, 0), a]);
    }
  }
  const M = tray(c.M);
  if (M) {
    // Dno z cegly, ktora sie w stopie rozpuszcza, w stalowej misie na nozkach.
    s.revolve([[0, 1.5], [M.R - 6, 1.5], [M.R + 11, 25], [M.R + 5, 28], [M.R - 10, 8], [0, 8]], f(P.brick), { o: [M.x, M.y, 0], n: 64, step: 26, paints: (n, a, b) => a[1] <= 25 && b[1] <= 25 && a[0] + b[0] > M.R * 1.9 && a[1] !== 8 && b[1] !== 8 || n === 0 ? f(P.steel) : f(P.brick) });
    s.revolve(ring(M.R + 4, M.R + 13, 24, 28), f(P.steel), { o: [M.x, M.y, 0], n: 64 }); E.dish = M;
    for (let j = 0; j < 12; j++) { const a = TAU * (j + 0.5) / 12, q = M.R + 6; s.bar([M.x + q * Math.cos(a), M.y - 1, q * Math.sin(a)], [M.x + (q + 4) * Math.cos(a), M.y + 24, (q + 4) * Math.sin(a)], 3.4, f(P.steel)); }
  }
  if (k.roof) {
    const { x, R: q, y, H: h, h: hall } = pond(c, i), e = 5, wall = f(P.tank); E.pond = { x, R: q - e, y0: y + e, y1: y + h - 4, top: y + h, hall };
    // Rura z reaktora i powrot schodza przez dach do obudowy. Woda w nich plynie sama, bo zimna jest ciezsza.
    const legs = () => {
      for (let j = 0; j < 8; j++) { const a = TAU * (j + 0.5) / 8, b = 0.84 * q, u = hall ? hall.top : i.y0 + H - 40 + (up + 40) * Math.sqrt(1 - (b / i.hw) ** 2.33); s.box([x + b * Math.cos(a) - 6, u - 3, b * Math.sin(a) - 6], [x + b * Math.cos(a) + 6, y, b * Math.sin(a) + 6], f(P.concrete)); }
      s.revolve([[0, 0], [q, 0], [q, h], [q - e, h], [q - e, e], [0, e]], wall, { o: [x, y, 0], n: 72, step: 40 }); s.revolve(ring(q - 0.5, q + 4, h * 0.30, h * 0.30 + 5), f(P.blue), { o: [x, y, 0], n: 72 }); s.revolve(ring(q - 0.5, q + 6, -4, 3), f(P.concrete), { o: [x, y, 0], n: 72 }); s.revolve(ring(q - 1, q + 4, h - 3, h + 2), f(P.steel), { o: [x, y, 0], n: 72 });
      s.revolve([[0, 11], [q * 0.3, 10], [q, 0.5], [q, 3.5], [q * 0.3, 13], [0, 14]], f(P.blue), { o: [x, y + h, 0], n: 72 });
      // Odpowietrzniki: tedy ucieka para, gdy zbiornik wrze.
      for (const [a, b] of [[0.6, 0.55], [2.4, 0.6], [4.2, 0.55]]) { const X = x + q * b * Math.cos(a), Z = q * b * Math.sin(a); s.tube(path([[X, y + h, Z], [X, y + h + 24, Z], [X + 10, y + h + 24, Z], [X + 10, y + h + 17, Z]], 9, { step: 30 }), 3.4, f(P.steel), { n: 10 }); }
      for (let j = 0; j < 26; j++) { const a = TAU * j / 26; s.bar([x + (q + 1) * Math.cos(a), y + h, (q + 1) * Math.sin(a)], [x + (q + 1) * Math.cos(a), y + h + 14, (q + 1) * Math.sin(a)], 1.3, f(P.rail)); } for (const v of [8, 14]) s.revolve(ring(q + 0.3, q + 1.7, h + v - 1.3, h + v), f(P.rail), { o: [x, y, 0], n: 52 });
      // Wezownica z miedzi miedzy dwoma kolektorami.
      for (let j = 0; j < 5; j++) { const v = e + 6 + (h - e - 26) * j / 4; for (const u of [0.34, 0.52, 0.70]) s.revolve(Array.from({ length: 6 }, (_, n) => [q * u + 2 * Math.cos(TAU * n / 6), v + 2 * Math.sin(TAU * n / 6)]), f(P.copper), { o: [x, y, 0], n: 40, crease: 70 }); }
      for (const d of [-1, 1]) for (const u of [0.34, 0.52, 0.70]) s.cyl([x + d * q * u, y + e, -1], [x + d * q * u, y + h - 16, -1], 2.8, f(P.copper), { n: 8 });
      // Para idzie z wytwornicy (albo z reaktora) pod kopula do wezownicy, a woda wraca druga rura. Obie schodza po scianie za maszynami.
      const v = c.M.all('boiler').find(b => b.cx > i.x0 && b.cx < i.x1) ?? c.M.all('vessel').find(b => b.cx > i.x0 && b.cx < i.x1), low = q => roof(q) - (c.boxed ? 22 : 34), out = R - 9;
      for (const [d, p] of [[-1, P.red], [1, P.blue]]) {
        const X = x + d * q * 0.34, Z = hall ? -q * 0.7 : -8, bx = (v?.cx ?? x) + d * 15 - x, far = -Math.sqrt(Math.max(400, out * out - bx * bx)), yn = v ? v.y0 + (v.y1 - v.y0) * (d < 0 ? 0.9 : 0.5) : i.y1 - H * 0.4, pts = [[X, y + e + 1, Z]], a = [X - x, Z], l = Math.hypot(...a);
        for (let n = 0; n <= 5; n++) { const t = n / 5, u = a[0] + (bx - a[0]) * t, z = a[1] + (far - a[1]) * t; pts.push([x + u, Math.min(low(Math.hypot(u, z)), n ? pts.at(-1)[1] : 1e6), z]); }
        pts.push([x + bx, yn, far]); if (v) pts.push([x + bx, yn, -v.hw * 0.9]);
        s.tube(bent(pts), 5.5, f(P.pipe), { n: 14 }); s.revolve(ring(5, 7.6, 0, 7), f(p), { o: [X, y - 9, Z], n: 16 }); if (v) s.cyl([x + bx, yn, -v.hw - 14], [x + bx, yn, -v.hw - 7], 7.8, f(p), { n: 16 });
      }
      const a = 0.9; for (const d of [-3.5, 3.5]) s.bar([x + (q + 5) * Math.cos(a) - d * Math.sin(a), y - 6, (q + 5) * Math.sin(a) + d * Math.cos(a)], [x + (q + 5) * Math.cos(a) - d * Math.sin(a), y + h + 12, (q + 5) * Math.sin(a) + d * Math.cos(a)], 1.4, f(P.rail)); for (let v = 0; v < h + 8; v += 6) s.bar([x + (q + 5) * Math.cos(a) + 3.5 * Math.sin(a), y + v, (q + 5) * Math.sin(a) - 3.5 * Math.cos(a)], [x + (q + 5) * Math.cos(a) - 3.5 * Math.sin(a), y + v, (q + 5) * Math.sin(a) + 3.5 * Math.cos(a)], 1, f(P.rail));
    };
    // Wybuch wodoru zrzuca zbiornik razem z kopula albo z dachem hali.
    s.with({ wreck: c.boxed ? WRECK.hall : WRECK.dome, mid: [x, y + h / 2, 0], land: [x - i.hw * 0.7, (c.boxed ? i.y1 : i.y0 + T) - 4, -i.hw * 0.5], axis: [0.5, 0.8], turn: 1.9, hop: 70, T: 2.2, wait: 0.1, host: undefined }, legs);
    E.pond.at = four(c, S => { const left = c.sheltered?.(S) ?? S[i.at + 4], y0 = E.pond.y0, busy = S[79]; return [S[17] > 0.5 || S[31] > 0.5 && c.boxed ? 1e6 : c.M.floor - (y0 + (E.pond.y1 - y0) * left), 0.12 + 0.3 * Math.min(1, busy * 2), 0.5 * Math.min(1, busy * 2), 0.8 * Math.min(1, busy * 2)]; });
    c.water({ shape: 0, x, y0: E.pond.y0, y1: E.pond.y1, R: q - e, r: 0.5, at: E.pond.at, group: g, glow: 0 });
    // Woda splywa po kopule cienka warstwa od zbiornika w dol.
    if (!c.boxed) E.film = { x, r0: q * 0.86, R: i.hw, y: i.y0 + H - 40, up: up + 40, low: i.y0 + H * 0.3 };
  }
  if (!Object.values(k).some(Boolean)) c.shelter = null;
}

/** To, co w wyposazeniu zyje: deszcz, zar plytek i woda na kopule. */
export function makeShelter(c) {
  const E = c.shelter; if (!E) return []; const out = [], add = (g, m, o) => { const q = new THREE.Mesh(g, m); q.frustumCulled = false; q.matrixAutoUpdate = false; q.renderOrder = o; m.uniforms.uFloor.value = c.M.floor; out.push(q); };
  const attr = (g, name, l, n) => g.setAttribute(name, new THREE.InstancedBufferAttribute(new Float32Array(l), n)), quad = () => { const g = new THREE.InstancedBufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0]), 3)); g.setIndex([0, 1, 2, 0, 2, 3]); return g; };
  if (E.rain) {
    // Krople leca od dysz do lustra, a co piata rozpryskuje sie na nim kregiem.
    const g = quad(), r = random(17), a = [], N = Math.round(Math.min(2600, 700 + E.R * 5)); for (let k = 0; k < N; k++) { const q = TAU * r(), e = Math.sqrt(r()) * (E.R - 14); a.push(e * Math.cos(q), e * Math.sin(q), r(), k % 5 ? r() : -r()); } attr(g, 'aA', a, 4); g.instanceCount = N;
    const wells = c.well ? [c.well.r0, c.well.top] : [0, -1e6];
    add(g, new Shader({ transparent: true, depthWrite: false, uniforms: own({ uCon: { value: new THREE.Vector4(E.con.cx, E.con.y0 + T, E.rain.y, E.con.at) }, uDeck: { value: new THREE.Vector2(...wells) } }), vertexShader: /* glsl */`
attribute vec4 aA; ${HEAD} uniform vec4 uCon; uniform vec2 uDeck; varying float vA, vK; varying vec2 vQ;
void main() {
  vec3 eye = (uInv * vec4(cameraPosition, 1.)).xyz; bool ring = aA.w < 0.; float pace = .85 + .35 * abs(aA.w), t = fract(aA.z + uTime * pace * (ring ? 1.9 : 1.)), on = state(76).y * step(aA.y, uCut[1] - 2.) * step(state(16).y, .5);
  float low = max(uCon.y, uFloor - state(int(uCon.w + .5)).x); if (length(aA.xy) > uDeck.x) low = max(low, uDeck.y); vec3 C = vec3(uCon.x + aA.x, 0., aA.y), f, P;
  if (ring) { C.y = low + .8; P = C + vec3(position.x, 0., position.y) * (2. + 11. * t); vA = .55 * (1. - t); }
  else { C.y = mix(uCon.z, low + 8., t); f = normalize(vec3(eye.x - C.x, 0., eye.z - C.z)); P = C + vec3(f.z, 0., -f.x) * position.x * max(.8, .0011 * distance(eye, C)) + vec3(0., position.y * (7. + 6. * abs(aA.w)), 0.); vA = .75 * smoothstep(0., .04, t) * smoothstep(1., .97, t); }
  vQ = position.xy; vK = ring ? 1. : 0.; vA *= on; gl_Position = on < .5 ? vec4(2., 2., 2., 1.) : projectionMatrix * modelViewMatrix * vec4(P, 1.);
}`, fragmentShader: /* glsl */`
precision highp float; uniform vec3 uFill; varying float vA, vK; varying vec2 vQ;
void main() { float d = length(vQ), a = vK > .5 ? smoothstep(1., .85, d) * smoothstep(.55, .8, d) : (1. - abs(vQ.x)) * (1. - vQ.y * vQ.y); if (a * vA < .004) discard; gl_FragColor = vec4(vec3(.40, .56, .74) + uFill * .35, a * vA); ${FINISH} }` }), 3);
  }
  if (E.hot.length) {
    const g = new THREE.InstancedBufferGeometry(), b = new THREE.BoxGeometry(1.7, 27, 13); g.index = b.index; g.setAttribute('position', b.attributes.position); g.setAttribute('normal', b.attributes.normal); attr(g, 'aA', E.hot.flat(), 4); g.instanceCount = E.hot.length;
    add(g, new Shader({ uniforms: own({ uAt: { value: E.con.at + 4 } }), vertexShader: /* glsl */`
attribute vec4 aA; ${HEAD} uniform float uAt; varying vec3 vP, vN; varying float vH, vCut, vY;
void main() { float c = cos(aA.w), s = sin(aA.w); mat3 m = mat3(vec3(-s, 0., c), vec3(0., 1., 0.), vec3(-c, 0., -s)); vP = aA.xyz + m * position; vN = m * normal; vH = state(int(uAt + .5)).y; vY = position.y / 13.5; vCut = uCut[1]; gl_Position = projectionMatrix * modelViewMatrix * vec4(vP, 1.); if (state(16).y > .5) gl_Position = vec4(2., 2., 2., 1.); }`, fragmentShader: /* glsl */`
${HEAD}${LIGHT}${EMBER} varying vec3 vP, vN; varying float vH, vCut, vY;
void main() { if (vP.z > vCut) discard; vec3 V = normalize((uInv * vec4(cameraPosition, 1.)).xyz - vP); vec3 c = lit(vec3(.42, .46, .50), normalize(vN), V, .4, .6, uFill * .6, .5) + ember(700. + 1100. * vH) * smoothstep(.01, .5, vH) * (.75 + .25 * vY) * 1.5; gl_FragColor = vec4(c, 1.); ${FINISH} }` }), 1);
  }
  if (E.film) {
    const F = E.film, p = [], idx = [], n = 72, m = 22; for (let j = 0; j <= m; j++) for (let k = 0; k <= n; k++) p.push(j / m, k / n, 0); for (let j = 0; j < m; j++) for (let k = 0; k < n; k++) { const a = j * (n + 1) + k; idx.push(a, a + 1, a + n + 1, a + 1, a + n + 2, a + n + 1); }
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array(p), 3)); g.setIndex(idx);
    add(g, new Shader({ transparent: true, depthWrite: false, side: THREE.DoubleSide, uniforms: own({ uDome: { value: new THREE.Vector4(F.x, F.y, F.R, F.up) }, uRun: { value: new THREE.Vector2(F.r0, F.low) } }), vertexShader: /* glsl */`
${HEAD} uniform vec4 uDome; uniform vec2 uRun; varying vec3 vP, vN; varying vec2 vU; varying float vK, vCut;
void main() {
  // Pierwsza polowa siatki lezy na kopule, a druga na scianie pod nia.
  float t = position.x, a = 6.28319 * position.y, r, y, e = min(t * 1.6, 1.), q0 = acos(clamp(pow(uRun.x / uDome.z, 1.163), 0., 1.)), q = mix(q0, 0., e); r = uDome.z * pow(max(cos(q), 0.), .86); y = uDome.y + uDome.w * sin(q); if (t > .625) y = mix(uDome.y, uRun.y, (t - .625) / .375);
  vec3 N = normalize(vec3(cos(a) * cos(q), sin(q) + .001, sin(a) * cos(q))); vP = vec3(uDome.x + r * cos(a), y, r * sin(a)) + N * 7.5; vN = N; vU = vec2(position.y, t); vK = smoothstep(.02, .5, state(76).w) * step(state(16).y, .5); vCut = uCut[1]; gl_Position = vK < .01 ? vec4(2., 2., 2., 1.) : projectionMatrix * modelViewMatrix * vec4(vP, 1.);
}`, fragmentShader: /* glsl */`
${HEAD}${LIGHT} varying vec3 vP, vN; varying vec2 vU; varying float vK, vCut;
void main() {
  if (vP.z > vCut) discard; float n = texture2D(uNoise, vec2(vU.x * 14., vU.y * 1.7 - uTime * .22)).g, m = texture2D(uNoise, vec2(vU.x * 34., vU.y * 4. - uTime * .55)).r, a = smoothstep(.06 + .5 * vU.y, .36 + .5 * vU.y, n + .25 * m) * vK * smoothstep(1., .5, vU.y);
  vec3 V = normalize((uInv * vec4(cameraPosition, 1.)).xyz - vP), N = normalize(vN + vec3(n - .5, 0., m - .5) * .7); a *= smoothstep(0., .22, abs(dot(normalize(vN), V))); if (dot(N, V) < 0.) N = -N; float f = .05 + .95 * pow(1. - max(dot(N, V), 0.), 5.);
  vec3 c = vec3(.10, .15, .19) * (uFill + uSunC * .12) + heaven(reflect(-V, N), 3.) * f + uSunC * pow(max(dot(reflect(-V, N), uSun), 0.), 60.) * .5; gl_FragColor = vec4(c, a * (.38 + .4 * f)); ${FINISH}
}` }), 2);
  }
  return out;
}

/** Klatka: para ze zbiornika na dachu, cieply gaz nad plytkami i gesta mgla, gdy pada. Wolane z `Havoc.step`. */
export function sheltered(hv, S, dt) {
  const { c, con, puffs: p } = hv, E = c.shelter; if (!E || S[17] > 0.5) return; const k = Math.sqrt(air()[0]), X = E.pond, hot = Math.min(1, S[79] * 1.6);
  if (X && hot > 0.03 && (S[con.at + 4] > 0.002 || hot > 0.1)) for (const [a, b] of [[0.6, 0.55], [2.4, 0.6], [4.2, 0.55]]) p.puff(STEAM, 7 * hot * dt * k, { at: [X.x + X.R * b * Math.cos(a) + 10, X.top + 22, X.R * b * Math.sin(a)], wide: 3, v: [10, 60 + 40 * hot, -4], spread: 12, size: 11, life: 4.2, grow: 2.2, alpha: 0.9 });
  if (E.film && hot > 0.05) p.puff(STEAM, 12 * hot * dt * k, { at: [E.film.x, E.film.y + E.film.up * 0.55, 0], wide: E.film.R * 0.8, high: 20, v: [12, 34, -6], spread: 14, size: 24, life: 4.5, grow: 1.6, alpha: 0.35 });
  if (E.hot.length && S[con.at + 5] > 0.05) { const h = S[con.at + 5], q = E.hot[Math.floor(Math.random() * E.hot.length)]; p.puff(STEAM, 9 * h * dt * k, { at: [q[0], q[1] + 24, q[2]], wide: 5, v: [0, 60, 0], spread: 8, size: 8, life: 2.2, alpha: 0.4, cage: 0 }); }
}

// ---- Rozerwana turbina -----------------------------------------------------------------------------------------

/** Ktora maszyne rozrywa: woda lamie pierwsza czesc turbiny, a lopatka i obroty ostatnia, z najdluzszymi lopatkami. */
export const victim = (M, how) => (how > 1 && M.find('low_turbine')) || M.find('turbine');
/** Dziura w kadlubie, wygiete blachy i lopatki na podlodze. Przed rozerwaniem nic z tego nie widac. */
export function torn(c) {
  const i = victim(c.M, 3); if (!i || c.M.hull) return; const s = c.s, g = G.gear, K = i.inner?.casing, R = K ? (K.y1 - K.y0) / 2 : i.hh, L = i.x1 - i.x0, y = i.axle, x = i.cx + L * (i.flip ? -0.12 : 0.12), k = 0.86, r = random(53), base = c.under(i.cx, i.y0), black = w(paint(0x131110, { rough: 0.95 }), g), edge = w(paint(0x54504c, { rough: 0.5, metal: 0.7, tex: TEX.steel }), g), body = w(paint(0x7d8d96, { rough: 0.5, metal: 0.4, tex: TEX.steel }), g), blade = w(paint(0xb9c0c4, { rough: 0.3, metal: 0.9, tex: TEX.steel }), g);
  const at = (a, u, q) => [x + u, y + q * Math.cos(a), q * Math.sin(a)], stay = mid => ({ wreck: WRECK.turbine, hidden: true, mid, land: mid, turn: 0, hop: 0, T: 0.02 }), n = 18, W = L * 0.3, A = 0.95;
  // Czarna dziura o poszarpanym brzegu na grzbiecie, troche od strony widza, i blachy wygiete na zewnatrz.
  const rim = Array.from({ length: n }, (_, j) => { const q = TAU * j / n, e = 0.8 + 0.34 * r(); return [0.2 + A * e * Math.sin(q) * 0.62, W * e * Math.cos(q)]; }), P0 = R * k + (K ? R * 0.13 : R * 0.12) + 2;
  s.with(stay([x, y + R, 0]), () => s.one(() => {
    const o = at(0.2, 0, P0), N = q => { const l = Math.hypot(0, q[1] - y, q[2]) || 1; return [0, (q[1] - y) / l, q[2] / l]; }, mid = s.vertex(o, N(o), 0, 0, black), id = rim.map(([a, u]) => { const q = at(a, u, P0); return s.vertex(q, N(q), u, a * R, black); }); id.forEach((v, j) => s.face(mid, id[(j + 1) % n], v));
    rim.forEach(([a, u], j) => { const [b, v] = rim[(j + 1) % n], h = 12 + 16 * r(), da = (a - 0.2) * 0.32, du = u * 0.34; const loop = [at(a, u, P0 - 3), at(b, v, P0 - 3), at((a + b) / 2 + da, (u + v) / 2 + du, P0 + h)]; const e1 = loop[1].map((q, t) => q - loop[0][t]), e2 = loop[2].map((q, t) => q - loop[0][t]), m = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]], l = Math.hypot(...m) || 1; for (const d of [1, -1]) { const nn = m.map(q => q * d / l), t = loop.map((q, z) => s.vertex(q, nn, z * 9, 0, d > 0 ? edge : body)); s.face(...(d > 0 ? t : [t[0], t[2], t[1]])); } });
  }));
  // Lopatki, kawalki kadluba i sruby na podlodze dookola.
  for (let j = 0; j < 46; j++) {
    const big = j < 7, a = (r() - 0.5) * 2.6, q = 40 + 210 * r() ** 0.8, z = (r() < 0.62 ? 1 : -1) * (R + 26 + q * 0.55), land = [Math.min(i.x1 + 160, Math.max(i.x0 - 160, x + (r() - 0.5) * 2 * (L + 90))), base + (big ? 3 : 2), z], mid = [x + (r() - 0.5) * W, y + R * 0.9, z > 0 ? 10 : -10];
    s.with({ wreck: WRECK.turbine, hidden: true, mid, land, axis: [Math.cos(a), Math.sin(a)], turn: (r() - 0.5) * 14, hop: 50 + 150 * r(), T: 0.8 + 0.8 * r(), wait: 0.02 + 0.05 * r() }, () => big ? s.box([mid[0] - 11 - 9 * r(), mid[1] - 1.6, mid[2] - 9 - 7 * r()], [mid[0] + 12, mid[1] + 1.6, mid[2] + 10], j & 1 ? body : edge) : s.box([mid[0] - 1.6, mid[1] - 0.6, mid[2] - 5 - 7 * r()], [mid[0] + 1.6, mid[1] + 0.6, mid[2] + 6], blade));
  }
  c.hurt = { x, y: y + R, z: R * 0.2, id: i.id };
}
/** Klatka po rozerwaniu: odlamki, para, olej na lozyskach i wodor z generatora, ktory plonie 25 minut. */
export function whirled(hv, S, dt, on, slow) {
  const how = S[80]; if (!(how > 0)) return; const { c, puffs: p } = hv, h = c.hurt, G0 = c.M.find('generator'), W = shared.uWreck.value, t = S[81], [k, big] = air(); if (!h || c.M.hull) return;
  const house = c.houses.find(q => h.x > q.x0 && h.x < q.x1), cage = hv.cage(h.x, h.y), at = [h.x, h.y + 4, h.z], left = Math.exp(-t / 7);
  if (on('wheel', true)) {
    if (how > 1 && t < 20) { slow(9); W[4] = 0; hv.shake = Math.max(hv.shake, 1); if (hv.open) { hv.say('wybuch', 0.8, 0.9); hv.say('odlamki', 1, 0.9, 0.15); hv.say('jek_stali', 0.8, 0.6, 0.3); hv.say('rumble', 1.1, 140, 0.03, 4); hv.say('pekniecie', 0.9, 0.6, 0.1); } p.puff(SPARK, 240 * k, { at, wide: 14, v: [0, 420, 60], spread: 520, size: 1.7, life: 1.8, heat: 1, cage }); p.puff(CHIP, 110 * k, { at, wide: 16, v: [0, 380, 40], spread: 420, size: 2.8, life: 2.6, cage }); p.puff(STEAM, 80 * k, { at, wide: 20, v: [0, 330, 40], spread: 200, size: 26 * big, life: 3.2, cage }); p.puff(DUST, 40 * k, { at, wide: 60, v: [0, 60, 0], spread: 160, size: 26, life: 4, cage }); }
    else { if (how > 1) W[4] = 60; if (how === 1 && t < 20) { slow(6); hv.shake = Math.max(hv.shake, 0.6); hv.say('jek_stali', 0.9, 0.5); hv.say('odlamki', 0.5, 0.7, 0.2); } }
  }
  if (left > 0.03) p.puff(STEAM, 60 * left * dt * k, { at: how > 1 ? at : [h.x, h.y - 20, 0], wide: how > 1 ? 9 : 40, v: how > 1 ? [0, 300 * left, 20] : [0, 40, 30], spread: 50, size: 15 * big, life: 2.4, grow: 2, cage });
  const fuel = Math.sqrt(S[87]); if (!G0 || how < 2 || t < 1.4 || fuel <= 0) return; const top = [G0.cx, G0.y1 + 2, 0], wide = G0.hw * 0.7, roof = house?.top ?? 1e6;
  if (on('oil', true) && t < 20) { slow(6); hv.flash = Math.max(hv.flash, light.rich ? 0.25 : 0); if (hv.open) { hv.say('wybuch', 0.7, 1.2); hv.say('rumble', 0.8, 120, 0.05, 3); } p.puff(BLAZE, 60 * k, { at: top, wide, high: 10, v: [0, 260, 30], spread: 240, size: 40 * big, life: 1.6, heat: 1, cage }); p.puff(SMOKE, 30 * k, { at: top, wide, high: 10, v: [0, 200, 0], spread: 120, size: 34 * big, life: 5, cage }); }
  p.puff(BLAZE, 24 * fuel * dt * k, { at: top, wide, high: 2, deep: 14, v: [4, 120, 8], spread: 24, size: 25 * big, life: 1.1, heat: 1, grow: 0.8, cage }); p.puff(FIRE, 18 * fuel * dt * k, { at: [h.x, h.y - 6, h.z], wide: 16, high: 3, v: [0, 80, 6], spread: 20, size: 15, life: 1, heat: 0.8, cage });
  p.puff(SMOKE, 9 * fuel * dt * k, { at: [top[0], top[1] + 50, 0], wide: wide * 0.8, high: 8, v: [10, 90, 0], spread: 24, size: 30 * big, life: 6, heat: 0.4, grow: 1.6, cage });
  // Dym wychodzi klapami w dachu hali.
  if (hv.open && house && t > 4) p.puff(SMOKE, 7 * fuel * Math.min(1, (t - 4) / 6) * dt * k, { at: [G0.cx, roof + 6, -house.D * 0.2], wide: 34, high: 3, v: [18, 150, -8], spread: 26, size: 40 * big, life: 11, heat: 0.1, grow: 2.6, lift: 2.4, alpha: 1.1 });
}
/** Swiatlo pozaru w hali maszyn, gdy nic wiekszego nie plonie. */
export function burning(hv, S) { const g = hv.c.M.find('generator'), fuel = Math.sqrt(S[87]), t = shared.uTime.value; return g && S[80] > 1.5 && S[81] > 1.4 && fuel > 0.02 ? { at: [g.cx, g.y1 + 50, 30], far: 520, k: 1.5 * fuel * (0.86 + 0.14 * Math.sin(t * 7.3) * Math.sin(t * 4.1)) } : null; }
