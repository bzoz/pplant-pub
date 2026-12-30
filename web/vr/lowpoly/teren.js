// Teren, skarpa i drzewa low-poly. Kazdy trojkat ma jedna normalna, a jej dlugosc niesie ton trojkata: laka jest lekko latana, choc lezy plasko.
import * as THREE from 'three';
import { paraRuch } from './cienie.js';

const los = (x, y) => { const s = Math.sin(x * 127.1 + y * 311.7) * 43758.5453; return s - Math.floor(s); };
/** Trojkat z normalna w gore; `ton` 0..1. */
function trojkat(P, N, a, b, c, ton) { const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]]; let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]; const L = Math.hypot(...n); if (L < 1e-9) return; if (n[1] < 0) { [b, c] = [c, b]; n = n.map(q => -q); } const k = (1 + ton) / L; P.push(...a, ...b, ...c); for (let i = 0; i < 3; i++) N.push(n[0] * k, n[1] * k, n[2] * k); }

/** Teren po horyzont: pierscienie wokol zakladu, coraz szersze, wiec z kazdej odleglosci trojkaty wygladaja na podobnie duze. */
export function teren(G, edge) {
  const Q = [[[0, G.height(0, 0), 0]]], P = [], N = []; for (let r = 6, j = 1; ; j++) {
    const ost = r >= edge, q = Math.min(r, edge), k = Math.max(6, q * 0.074), n = Math.round(6.2832 * q / k), w = ost ? 0 : 0.55; Q.push(Array.from({ length: n }, (_, i) => { const a = 6.2832 * (i + (j % 2) * 0.5 + w * (los(i, j) - 0.5)) / n, R = q + w * k * (los(j, i + 77) - 0.5), x = R * Math.cos(a), z = R * Math.sin(a); return [x, G.height(x, z) - (q > edge * 0.9 ? 60 : 0), z, a]; })); if (ost) break; r += k; }
  // Sasiednie pierscienie maja rozna liczbe wezlow, wiec zszywa je suwak: idzie dalej ten, ktorego nastepny wezel jest blizej.
  for (let j = 0; j + 1 < Q.length; j++) { const A = Q[j], B = Q[j + 1], n = A.length, m = B.length, kat = (L, i) => i < L.length ? L[i][3] ?? 0 : L[i - L.length][3] + 6.2832, v = (L, i) => L[i % L.length].slice(0, 3); let i = 0, k = 0; while (i < n && n > 1 || k < m) { const t = los(i * 3 + 1, j * 7 + k); if (n > 1 && (k >= m || i < n && kat(A, i + 1) < kat(B, k + 1))) { trojkat(P, N, v(A, i), v(A, i + 1), v(B, k), t); i++; } else { trojkat(P, N, v(A, i), v(B, k), v(B, k + 1), t); k++; } } }
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('normal', new THREE.Float32BufferAttribute(N, 3)); return g;
}
/** Para nad chlodnia: kwadraty zmieniaja sie w bryly o 80 sciankach, nieprzezroczyste, wiec nie trzeba ich ukladac od najdalszej. */
export function klab(g, m) {
  const k = new THREE.IcosahedronGeometry(1, 1), P = k.attributes.position; for (let i = 0; i < P.count; i++) { const f = 0.84 + 0.30 * los(Math.round(P.getX(i) * 50), Math.round(P.getY(i) * 50) + 9 * Math.round(P.getZ(i) * 50)); P.setXYZ(i, P.getX(i) * f, P.getY(i) * f * 0.9, P.getZ(i) * f); }
  g.setIndex(null); g.setAttribute('position', P); m.transparent = false; m.depthWrite = true; m.side = THREE.DoubleSide; m.vertexShader = paraRuch(m.vertexShader);
}

/** Skarpa pod chlodnia: wierzch i cztery stoki z trojkatow, lekko pofalowane w srodku. */
export function skarpa({ x0, x1, z0, z1, top, sl, right }, U, P, N) {
  const a = right ? x0 : x0 - sl, b = right ? x1 + sl : x1, A = [], B = [], pole = (o, p, q, r, k) => { // Rogi: dol lewy, dol prawy, gora prawa, gora lewa.
    const nu = Math.max(1, Math.round(Math.hypot(p[0] - o[0], p[2] - o[2]) / U / 6)), nv = Math.max(1, Math.round(Math.hypot(r[0] - o[0], r[1] - o[1], r[2] - o[2]) / U / 6)), at = []; for (let j = 0; j <= nv; j++) for (let i = 0; i <= nu; i++) { const w = i && j && i < nu && j < nv ? 1 : 0, u = (i + w * 0.6 * (los(i + k, j) - 0.5)) / nu, v = (j + w * 0.6 * (los(j, i + k) - 0.5)) / nv, h = w * (k ? 0.5 : 0) * (los(i * 3 + k, j * 5) - 0.4); at.push([0, 1, 2].map(e => ((o[e] * (1 - u) + p[e] * u) * (1 - v) + (r[e] * (1 - u) + q[e] * u) * v) / U + (e === 1 ? h : 0))); }
    for (let j = 0; j < nv; j++) for (let i = 0; i < nu; i++) { const w = j * (nu + 1) + i, [e, f, g, h] = [at[w], at[w + 1], at[w + nu + 2], at[w + nu + 1]]; if (los(i, j + k) < 0.5) { trojkat(A, B, e, f, g, los(i, j * 3 + k)); trojkat(A, B, e, g, h, los(i * 7, j + k)); } else { trojkat(A, B, e, f, h, los(i, j * 3 + k)); trojkat(A, B, f, g, h, los(i * 7, j + k)); } }
  };
  pole([x0, top, z1], [x1, top, z1], [x1, top, z0], [x0, top, z0], 0); pole([a, 0, z1 + sl], [b, 0, z1 + sl], [x1, top, z1], [x0, top, z1], 1); pole([b, 0, z0 - sl], [a, 0, z0 - sl], [x0, top, z0], [x1, top, z0], 2);
  if (right) pole([b, 0, z1 + sl], [b, 0, z0 - sl], [x1, top, z0], [x1, top, z1], 3); else pole([a, 0, z0 - sl], [a, 0, z1 + sl], [x0, top, z1], [x0, top, z0], 4); P.push(...A); N.push(...B);
}

// ---- Drzewa ----------------------------------------------------------------------------------------------------

/** Jedno drzewo o wysokosci 1: pien, swierk ze stozkow i korona lisciasta. Shader zostawia z tego to, co pasuje do gatunku. `aCzesc`: 0 pien, 1 swierk, 2 korona, 3 dalekie drzewo, a ulamek to ton. */
function wzorzec(ile) {
  const P = [], C = [], blisko = ile === 0, tr = (a, b, c, k) => { P.push(...a, ...b, ...c); C.push(k, k, k); };
  const krag = (n, r, y, f = 0, s = 0) => Array.from({ length: n }, (_, i) => { const a = 6.2832 * (i + f) / n, q = r * (1 + s * (los(i, n + y) - 0.5)); return [q * Math.cos(a), y + s * 0.08 * (los(i * 3, y) - 0.5), q * Math.sin(a)]; });
  const stozek = (n, r, y, Y, f, k) => { const l = krag(n, r, y, f, blisko ? 0.35 : 0); l.forEach((p, i) => tr(p, l[(i + 1) % n], [0, Y, 0], k + 0.35 * los(i, y * 9))); };
  if (ile > 1) { // Z daleka drzewo to ostroslup; blizej ma tez spod.
    const l = krag(4, 1, 0); l.forEach((p, i) => { const q = l[(i + 1) % 4]; tr(p, q, [0, 1, 0], 3 + 0.4 * los(i, 1)); if (ile < 3) tr(p, q, [0, -1, 0], 3); });
  } else {
    if (blisko) { const d = krag(4, 0.030, 0), g = krag(4, 0.018, 0.42); d.forEach((p, i) => { const j = (i + 1) % 4; tr(p, d[j], g[j], 0.1); tr(p, g[j], g[i], 0.1); }); }
    // Szerokosc 1 to polowa szerokosci korony; proporcje gatunku dodaje shader.
    if (blisko) for (const [r, y, Y, f] of [[1, 0.10, 0.52, 0], [0.78, 0.33, 0.76, 0.5], [0.52, 0.58, 1, 0.2]]) stozek(6, r, y, Y, f, 1); else { stozek(5, 0.95, 0.08, 0.62, 0, 1); stozek(4, 0.62, 0.45, 1, 0.5, 1); }
    // Korona: dwa pierscienie i czubki, kazdy wezel wysuniety inaczej.
    const kula = (o, r, h, n, k) => { const a = krag(n, r * 0.92, o[1] - h * 0.32, 0, 0.45), b = krag(n, r * 0.86, o[1] + h * 0.38, 0.5, 0.45), dz = p => [p[0] + o[0], p[1], p[2] + o[2]], A = a.map(dz), B = b.map(dz), d = [o[0], o[1] - h, o[2]], g = [o[0] + 0.08 * r, o[1] + h, o[2]]; for (let i = 0; i < n; i++) { const j = (i + 1) % n; tr(A[i], A[j], d, k + 0.1 * los(i, 1)); tr(A[i], A[j], B[i], k + 0.4 * los(i, 2)); tr(A[j], B[j], B[i], k + 0.4 * los(i, 3)); tr(B[i], B[j], g, k + 0.15 + 0.35 * los(i, 4)); } };
    if (blisko) { kula([0.02, 0.70, 0], 0.74, 0.29, 6, 2); kula([0.44, 0.47, 0.22], 0.56, 0.21, 5, 2); kula([-0.42, 0.52, -0.18], 0.58, 0.22, 5, 2); kula([0.02, 0.42, -0.46], 0.48, 0.18, 5, 2); } else kula([0, 0.56, 0], 0.98, 0.42, 4, 2);
  }
  const g = new THREE.InstancedBufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('aCzesc', new THREE.Float32BufferAttribute(C, 1)); return g;
}
/** Do ilu metrow siegaja kolejne wzorce: pelne drzewa, po 25 trojkatow, po 8, a dalej po 4. */
const DO = [260, 560, 1500, Infinity];
/** Las z `world.js` (posortowany od najblizszych) dostaje bryly. Zwraca dwie geometrie: dla lasu i dla cieni. */
export function drzewa(las, T) {
  const daj = (g, od, ile) => { for (const [n, k] of [['aTree', 'a'], ['aKind', 'k']]) g.setAttribute(n, new THREE.InstancedBufferAttribute(new Float32Array(T.slice(od, od + ile).flatMap(t => t[k])), 4)); g.instanceCount = ile; return g; }, kon = DO.map(d => T.filter(t => t.d < d).length);
  if (!las.dal) las.dal = DO.slice(1).map(() => { const m = new THREE.Mesh(new THREE.BufferGeometry(), las.mesh.material); m.frustumCulled = false; m.renderOrder = las.mesh.renderOrder; las.mesh.add(m); return m; }); las.ile = kon.map((k, i) => k - (kon[i - 1] ?? 0)); las.dal.forEach((m, i) => { m.geometry.dispose(); m.geometry = daj(wzorzec(i + 1), kon[i], las.ile[i + 1]); });
  // `camera.js` czyta polozenia wszystkich drzew z siatki lasu, wiec ma ona pelna liste, a rysuje tylko poczatek.
  const g = daj(wzorzec(0), 0, T.length); g.instanceCount = kon[0]; const c = wzorzec(0); c.setAttribute('aTree', g.attributes.aTree); c.setAttribute('aKind', g.attributes.aKind); c.instanceCount = T.filter(t => t.d < 130).length; return [g, c];
}
/** W goglach rysuje sie tylko 5200 najblizszych drzew. */
export function przerzedz(las, malo) { if (!las.dal) return; let zostalo = malo ? 5200 : Infinity; [las.mesh, ...las.dal].forEach((m, i) => { m.geometry.instanceCount = Math.min(las.ile[i], zostalo); zostalo -= m.geometry.instanceCount; }); }
