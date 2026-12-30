// Miasto na horyzoncie, przy koncu linii wysokiego napiecia. W nocy widac, czy ma prad: gasnie dzielnica po dzielnicy i tak samo sie budzi.
// Wczytuje sie dopiero, gdy elektrownia juz stoi, wiec start strony na nie nie czeka.
import * as THREE from 'three';
import { Shader } from './tier.js';
import { FINISH } from './look.js';
import { K } from './styl.js';
import { own, HEAD, EYE, random, TOWN } from './world.js';

/** Ile miasto ma dzielnic (`STREETS` w src/island.rs) i jak szeroka jest kazda, w metrach. */
const PARTS = 6, WIDE = 175, order = [2, 3, 1, 4, 0, 5];

export class Town {
  constructor(world) {
    this.world = world; this.power = 1; this.root = new THREE.Group(); const p = this.uPower = { value: new Float32Array(PARTS).fill(1) }, u = own({ uPower: p });
    const glsl = `uniform float uPower[${PARTS}]; varying float vPow;`;
    this.blocks = new THREE.Mesh(new THREE.BufferGeometry(), new Shader({ vertexColors: true, uniforms: u, vertexShader: `${EYE} ${glsl} attribute vec4 aWall; varying vec3 vN, vC; varying vec4 vW; void main() { vP = position; vN = normal; vC = color; vW = vec4(aWall.xyz, 0.); vPow = uPower[int(aWall.w + .5)]; vEye = eye(); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }`, fragmentShader: (K ? K.cienie.miasto : f => f)(/* glsl */`
${HEAD}
${glsl} varying vec3 vP, vN, vC, vEye; varying vec4 vW;
float los(vec2 p) { return fract(sin(dot(p, vec2(12.99, 78.23))) * 43758.5); }
void main() {
  vec3 N = normalize(vN), V = vEye - vP; float d = length(V); vec3 c = vC, lit = vec3(0.);
  if (vW.z > 0.) { // Sciana z oknami: z daleka zlewaja sie w jedna szara plame.
    vec2 q = vW.xy / vec2(3.3, 2.9), i = floor(q), f = abs(fract(q) - vec2(.5, .55)), w = fwidth(q); float far = smoothstep(.45, 1.5, max(w.x, w.y)), o = mix(step(f.x, .29) * step(f.y, .27), .31, far), h = los(i + vW.z), on = mix(step(h, .36) * (.35 + 1.1 * fract(h * 97.)), .30, far * far);
    c = mix(c, vec3(.045, .055, .065), o); lit = mix(vec3(1.5, .80, .28), vec3(.75, .92, 1.1), step(.88, fract(h * 53.)) * (1. - far)) * o * on;
  }
  vec3 o = c * (uSunC * max(dot(N, uSun), 0.) * .3183 + uFill * (.8 + .2 * N.y)) + c * vec3(.30, .19, .09) * uNight * vPow * exp(-max(vW.y, 0.) / 9.) + lit * uNight * vPow * .85;
  gl_FragColor = vec4(mist(o, -V, d), 1.);
  ${FINISH}
}`) }));
    const dot = `varying vec3 vC; varying float vA; void main() { float r = length(gl_PointCoord - .5) * 2.; gl_FragColor = vec4(vC * vA * exp(-r * r * 3.2) * smoothstep(1., .7, r), 0.); ${FINISH} }`;
    this.lamps = new THREE.Points(new THREE.BufferGeometry(), new Shader({ transparent: true, depthWrite: false, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor, uniforms: u, vertexShader: `${EYE} uniform float uNight; uniform float uPower[${PARTS}]; attribute vec4 aLamp; varying vec3 vC; varying float vA; void main() { vP = position; vEye = eye(); float d = distance(vP, vEye); vC = aLamp.y > .5 ? vec3(1.3, .10, .05) : mix(vec3(1.5, .80, .28), vec3(1.05, 1.05, 1.0), aLamp.z); vA = uNight * (aLamp.y > .5 ? 1. : uPower[int(aLamp.x + .5)]) * exp(-d / 5200.); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); gl_PointSize = clamp(projectionMatrix[1][1] * 2600. / d * (1. + aLamp.w), 1.6, 7.); if (vA < .01) gl_Position = vec4(2., 2., 2., 1.); }`, fragmentShader: dot }));
    // Luna nad miastem: poswiata na niebie, osobna dla kazdej dzielnicy.
    this.glow = new THREE.Mesh(new THREE.PlaneGeometry(1, 1), new Shader({ transparent: true, depthWrite: false, side: THREE.DoubleSide, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor, uniforms: u, vertexShader: `varying vec2 vQ; void main() { vQ = position.xy + vec2(0., .5); vec3 p = vec3(${TOWN[0].toFixed(1)} + position.x * 3200., vQ.y * 520., ${(TOWN[1] - 300).toFixed(1)}); gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 1.); }`, fragmentShader: `uniform float uNight, uPower[${PARTS}]; varying vec2 vQ; void main() { float g = 0.; for (int k = 0; k < ${PARTS}; k++) { float x = vQ.x * 3200. - (float(k) - 2.5) * ${WIDE.toFixed(1)}; g += uPower[k] * exp(-x * x / 90000.); } g *= exp(-vQ.y * 5.5) * smoothstep(1., .55, vQ.y) * smoothstep(.5, .32, abs(vQ.x)); gl_FragColor = vec4(vec3(.050, .031, .014) * g * uNight, 0.); ${FINISH} }` }));
    this._build(); [this.blocks, this.lamps, this.glow].forEach((m, i) => { m.frustumCulled = false; m.renderOrder = [0, 5, 4][i]; this.root.add(m); });
  }
  _build() {
    const G = this.world.ground, r = random(1986), P = [], N = [], C = [], W = [], I = [], L = [], A = []; let n = 0; const ok = (x, z) => G.read(x, z, 2) < 0.02;
    const box = (part, x, z, w, d, h, turn, rgb, wall = true, y0 = null) => {
      const c = Math.cos(turn), s = Math.sin(turn), y = y0 ?? G.height(x, z) - 1, seed = 1 + Math.floor(r() * 900), at = (a, b) => [x + a * c - b * s, z + a * s + b * c];
      const face = (a, b, nx, nz, l) => { const [x0, z0] = at(...a), [x1, z1] = at(...b); P.push(x0, y, z0, x1, y, z1, x1, y + h, z1, x0, y + h, z0); for (let k = 0; k < 4; k++) { N.push(nx * c - nz * s, 0, nx * s + nz * c); C.push(...rgb); } const t = wall ? seed : 0; W.push(0, 0, t, part, l, 0, t, part, l, h, t, part, 0, h, t, part); I.push(n, n + 1, n + 2, n, n + 2, n + 3); n += 4; };
      const a = w / 2, b = d / 2; face([-a, b], [a, b], 0, 1, w); face([a, -b], [-a, -b], 0, -1, w); face([a, b], [a, -b], 1, 0, d); face([-a, -b], [-a, b], -1, 0, d); const q = [[-a, b], [a, b], [a, -b], [-a, -b]].map(v => at(...v)); for (const [u, v] of q) { P.push(u, y + h, v); N.push(0, 1, 0); C.push(...rgb.map(v => v * 0.55)); W.push(0, h, 0, part); } I.push(n, n + 1, n + 2, n, n + 2, n + 3); n += 4; return y + h;
    };
    const lamp = (part, x, y, z, red = 0, big = 0) => { L.push(x, y, z); A.push(part, red, r() < 0.12 ? 1 : 0, big); };
    const wall = [[0.62, 0.60, 0.55], [0.56, 0.52, 0.45], [0.66, 0.63, 0.60], [0.48, 0.40, 0.33], [0.55, 0.57, 0.58]], any = () => wall[Math.floor(r() * wall.length)].map(v => v * (0.85 + 0.25 * r()));
    for (let k = 0; k < PARTS; k++) {
      const cx = TOWN[0] + (k - 2.5) * WIDE, part = order[k], kind = ['bloki', 'stare', 'bloki', 'wieze', 'fabryka', 'domy'][k];
      for (let j = 0; j < 7; j++) for (let i = 0; i < 4; i++) {
        const x = cx + (i - 1.5) * 46 + (r() - 0.5) * 12, z = TOWN[1] + (3 - j) * 74 + (r() - 0.5) * 18; if (!ok(x, z)) continue; const q = r();
        if (kind === 'bloki') box(part, x, z, 34 + 16 * r(), 11.5, r() < 0.55 ? 32 : 15, (q < 0.7 ? 0 : Math.PI / 2) + 0.06, any()); else if (kind === 'wieze') box(part, x, z, 21, 21, 34 + 6 * Math.floor(r() * 5), 0.15, any()); else if (kind === 'stare') for (let e = 0; e < 3; e++) box(part, x + (e - 1) * 19, z + (r() - 0.5) * 16, 15 + 6 * r(), 13, 11 + 9 * r(), (r() - 0.5) * 0.3, any()); else if (kind === 'fabryka' ? q < 0.5 : false) box(part, x, z, 52, 30, 9 + 6 * r(), 0.05, [0.42, 0.45, 0.46]); else for (let e = 0; e < 4; e++) box(part, x + (e % 2 - 0.5) * 27, z + (e < 2 ? -1 : 1) * 16, 10 + 3 * r(), 9, 6 + 2.5 * r(), r() * 0.4, any());
        for (let e = 0; e < 3; e++) lamp(part, x + (e - 1) * 22, G.height(x, z) + 9, z + 30);
      }
    }
    // To, po czym poznaje sie miasto z daleka: kosciol, komin cieplowni i maszt z czerwonymi swiatlami.
    const land = (part, x, z, f) => { for (let k = 0; k < 40; k++) { const a = x + (r() - 0.5) * k * 8, b = z + (r() - 0.5) * k * 8; if (ok(a, b)) return f(a, b); } };
    land(3, TOWN[0] - 1.4 * WIDE, TOWN[1] + 160, (x, z) => { box(3, x, z, 14, 34, 19, 0, [0.42, 0.24, 0.17], false); const y = box(3, x, z + 19, 9, 9, 46, 0, [0.42, 0.24, 0.17], false); box(3, x, z + 19, 4, 4, 14, 0.4, [0.13, 0.22, 0.19], false, y); lamp(3, x, y - 12, z + 24, 0, 0.6); });
    land(0, TOWN[0] + 1.55 * WIDE, TOWN[1] + 120, (x, z) => { let y = G.height(x, z) - 1; for (let k = 0; k < 6; k++) { box(0, x, z, 7.6 - 0.6 * k, 7.6 - 0.6 * k, 20, 0.4, k % 2 || k < 3 ? [0.62, 0.60, 0.57] : [0.55, 0.10, 0.07], false, y); y += 20; } for (const q of [y, y - 45]) lamp(0, x, q, z + 5, 1, 0.3); });
    land(5, TOWN[0] + 2.3 * WIDE, TOWN[1] - 120, (x, z) => { const y = G.height(x, z); for (let k = 0; k < 9; k++) box(5, x, z, 3.4 - 0.3 * k, 3.4 - 0.3 * k, 18, 0, k % 2 ? [0.7, 0.7, 0.7] : [0.55, 0.10, 0.07], false, y + 18 * k); for (const q of [162, 108, 54]) lamp(5, x, y + q, z + 3, 1, 0.3); });
    const g = this.blocks.geometry, F = (k, a, s) => g.setAttribute(k, new THREE.Float32BufferAttribute(a, s)); F('position', P, 3); F('normal', N, 3); F('color', C, 3); F('aWall', W, 4); g.setIndex(I); const l = this.lamps.geometry; l.setAttribute('position', new THREE.Float32BufferAttribute(L, 3)); l.setAttribute('aLamp', new THREE.Float32BufferAttribute(A, 4));
  }
  /** `on`: jaka czesc miasta ma prad. Dzielnice gasna i zapalaja sie po kolei. Zwraca, czy cos sie zmienilo. */
  tick(dt, on) {
    const was = this.power, d = on - was; if (!d) return false; this.power = Math.abs(d) < 1e-3 ? on : was + Math.sign(d) * Math.min(Math.abs(d), dt * (d < 0 ? 0.55 : 0.12)); const a = this.uPower.value; for (let k = 0; k < PARTS; k++) { const v = Math.min(1, Math.max(0, this.power * PARTS - k)); a[k] = v * v * (3 - 2 * v); } return true;
  }
  dispose() { for (const m of [this.blocks, this.lamps, this.glow]) { m.geometry.dispose(); m.material.dispose(); } this.root.removeFromParent(); }
}
