// Osobny watek: ile nieba, slonca i swiatla lamp dochodzi do kazdego wierzcholka. Liczy to procesor, wiec karta telefonu nie dostaje tej pracy wcale.
let job = null;
const SIZE = 224, SUN = 512, wait = () => new Promise(f => setTimeout(f));

/** Makieta widziana z kierunku `d` jako kwadrat 0..size; trzecia liczba to odleglosc, mniejsza blizej zrodla swiatla. */
function aim(d, [lo, hi], size) {
  const [x, y, z] = d, up = Math.abs(y) > 0.9 ? [1, 0, 0] : [0, 1, 0]; let u = [up[1] * z - up[2] * y, up[2] * x - up[0] * z, up[0] * y - up[1] * x]; const l = Math.hypot(...u); u = u.map(q => q / l); const v = [y * u[2] - z * u[1], z * u[0] - x * u[2], x * u[1] - y * u[0]];
  return [u, v, [-x, -y, -z]].map((a, k) => { let p = 0, q = 0; for (let i = 0; i < 3; i++) { p += Math.min(a[i] * lo[i], a[i] * hi[i]); q += Math.max(a[i] * lo[i], a[i] * hi[i]); } const s = k < 2 ? size / (q - p + 8) : 1; return [a[0] * s, a[1] * s, a[2] * s, -(p - 4) * s, q - p]; });
}
/** Mapa odleglosci: dla kazdego punktu najblizsza bryla. To, co zabralo ciecie, nie zaslania. */
async function depth(j, M, size, cut, alive) {
  const map = new Float32Array(size * size).fill(1e9), [A, B, C] = M; let work = 0;
  for (const { p, group, index, lit } of j.meshes) {
    if (!lit) continue; const n = p.length / 3, X = new Float32Array(n), Y = new Float32Array(n), Z = new Float32Array(n);
    for (let i = 0, k = 0; i < n; i++, k += 3) { const x = p[k], y = p[k + 1], z = p[k + 2]; X[i] = A[0] * x + A[1] * y + A[2] * z + A[3]; Y[i] = B[0] * x + B[1] * y + B[2] * z + B[3]; Z[i] = C[0] * x + C[1] * y + C[2] * z + C[3]; }
    for (let t = 0; t < index.length; t += 3) {
      const a = index[t], b = index[t + 1], c = index[t + 2], edge = cut[group[a]], za = p[3 * a + 2], zb = p[3 * b + 2], zc = p[3 * c + 2]; if (za > edge && zb > edge && zc > edge) continue; const split = za > edge || zb > edge || zc > edge;
      const xa = X[a], ya = Y[a], xb = X[b], yb = Y[b], xc = X[c], yc = Y[c], area = (xb - xa) * (yc - ya) - (xc - xa) * (yb - ya); if (Math.abs(area) < 1e-6) continue;
      const x0 = Math.max(0, Math.ceil(Math.min(xa, xb, xc) - 0.5)), x1 = Math.min(size - 1, Math.floor(Math.max(xa, xb, xc) - 0.5)), y0 = Math.max(0, Math.ceil(Math.min(ya, yb, yc) - 0.5)), y1 = Math.min(size - 1, Math.floor(Math.max(ya, yb, yc) - 0.5)); if (x0 > x1 || y0 > y1) continue;
      const s = 1 / area, du = (yc - ya) * s, dv = -(yb - ya) * s; work += (x1 - x0 + 1) * (y1 - y0 + 1);
      for (let y = y0; y <= y1; y++) {
        const Q = y + 0.5 - ya; let u = ((x0 + 0.5 - xa) * (yc - ya) - Q * (xc - xa)) * s, v = (Q * (xb - xa) - (x0 + 0.5 - xa) * (yb - ya)) * s;
        for (let x = x0, i = y * size + x0; x <= x1; x++, i++, u += du, v += dv) if (u >= 0 && v >= 0 && u + v <= 1) { const w = 1 - u - v, e = w * Z[a] + u * Z[b] + v * Z[c]; if (e < map[i] && !(split && w * za + u * zb + v * zc > edge)) map[i] = e; }
      }
      if (work > 4e6) { work = 0; await wait(); if (!alive()) return null; }
    }
  }
  return map;
}
/** Ile swiatla z kierunku widzi punkt, srednio z czterech sasiednich miejsc mapy. */
function seen(map, size, M, x, y, z, slack) {
  const [A, B, C] = M, u = A[0] * x + A[1] * y + A[2] * z + A[3], v = B[0] * x + B[1] * y + B[2] * z + B[3], e = C[0] * x + C[1] * y + C[2] * z + C[3] - slack, at = (p, q) => p < 0 || q < 0 || p >= size || q >= size || map[(q | 0) * size + (p | 0)] >= e;
  return (at(u - 0.5, v - 0.5) + at(u + 0.5, v - 0.5) + at(u - 0.5, v + 0.5) + at(u + 0.5, v + 0.5)) / 4;
}
const byte = (v, range) => Math.min(255, Math.max(0, 255 * Math.sqrt(v / range)));

/** Lampy w budynkach i poswiata rdzenia: raz na elektrownie. */
async function lamps(j, alive) {
  const [cx, cy, cz, cr] = j.core, [rx, rz, rr] = j.reach;
  for (let m = 0; m < j.meshes.length; m++) {
    const { p, v, up, step, lit } = j.meshes[m], n = p.length / 3, out = new Uint8Array(4 * n); if (!lit) continue;
    for (let i = 0; i < n; i++) {
      const x = p[3 * i], y = p[3 * i + 1], z = p[3 * i + 2], a = v[step * i] / up, b = v[step * i + 1] / up, c = v[step * i + 2] / up; let R = 0, G = 0, B = 0;
      for (const [lx, ly, lz, far, rgb, half] of j.lamps) { const dx = lx - x; if (Math.abs(dx) > (half ?? 1e6)) continue; const dy = ly - y, dz = lz - z, r = Math.sqrt(dx * dx + dy * dy + dz * dz); if (r >= far) continue; const k = 1 - r / far, w = k * k * (0.35 + 0.65 * Math.max(0, (a * dx + b * dy + c * dz) / Math.max(r, 1))); R += rgb[0] * w; G += rgb[1] * w; B += rgb[2] * w; }
      out[4 * i] = byte(R, j.range.lamp); out[4 * i + 1] = byte(G, j.range.lamp); out[4 * i + 2] = byte(B, j.range.lamp);
      if ((x - rx) ** 2 + (z - rz) ** 2 < rr * rr) { const dx = cx - x, dy = (cy - y) * 0.55, dz = cz - z, r = Math.hypot(dx, dy, dz), k = Math.max(0, 1 - r / cr); out[4 * i + 3] = 255 * Math.min(1, k * k * (0.25 + 0.75 * Math.max(0, (a * dx + b * dy + c * dz) / Math.max(r, 1e-3)))); }
      if (i % 40000 === 39999) { await wait(); if (!alive()) return; }
    }
    postMessage({ id: j.id, mesh: m, lamp: out }, [out.buffer]);
  }
}
/** Niebo z kilkunastu stron i slonce. Po pierwszych kilku kierunkach obraz jest juz prawie gotowy. */
async function sky(j, { cut, open, sun }, alive) {
  const sums = j.meshes.map(m => new Float32Array(m.p.length)), light = j.meshes.map(m => new Float32Array(m.p.length / 3).fill(1)), N = j.dirs.length;
  const show = k => j.meshes.forEach(({ lit }, m) => { if (!lit) return; const s = sums[m], n = light[m].length, out = new Uint8Array(4 * n), e = N / k; for (let i = 0; i < n; i++) { for (let c = 0; c < 3; c++) out[4 * i + c] = byte(s[3 * i + c] * e, j.range.sky); out[4 * i + 3] = 255 * light[m][i]; } postMessage({ id: j.id, mesh: m, sky: out }, [out.buffer]); });
  for (let k = -1; k < N; k++) {
    const d = k < 0 ? sun : j.dirs[k], size = k < 0 ? SUN : SIZE, M = aim(d, j.box, size), map = await depth(j, M, size, cut, alive); if (!map) return; const slack = 0.9 * Math.max(M[0][4], M[1][4]) / size, toward = Math.max(0, d[0] * sun[0] + d[1] * sun[1] + d[2] * sun[2]);
    // Te same barwy nieba, co w `look.js`.
    let c = [0, 0, 0], back = [0, 0, 0]; if (k >= 0) { const w = 3.4 / N, h = 1 - Math.max(0, d[1]), o = d[1] < 0 ? 0 : (0.60 + 0.5 * h * h + 0.55 * toward ** 3) * 2.25 / N; c = open ? [(0.40 + 0.10 * h) * o, (0.47 + 0.08 * h) * o, (0.70 - 0.02 * h) * o] : [0.34 + 0.40 * toward, 0.42 + 0.34 * toward, 0.56 + 0.22 * toward].map(q => q * w * (d[1] < 0 ? 0.5 : 1)); back = open ? [0.155 / N, 0.145 / N, 0.115 / N] : [0.11 / N, 0.10 / N, 0.10 / N]; }
    for (let m = 0; m < j.meshes.length; m++) {
      const { p, v, up, step, lit } = j.meshes[m], s = sums[m], n = p.length / 3; if (!lit) continue;
      for (let i = 0; i < n; i++) {
        const a = v[step * i] / up, b = v[step * i + 1] / up, e = v[step * i + 2] / up, dot = a * d[0] + b * d[1] + e * d[2], x = p[3 * i] + a * 3, y = p[3 * i + 1] + b * 3, z = p[3 * i + 2] + e * 3;
        if (k < 0) { light[m][i] = dot > 0 ? seen(map, size, M, x, y, z, slack) : 1; continue; }
        const g = 0.35 + 0.65 * Math.max(-b, 0) + 0.15 * (1 - Math.abs(b)), f = dot > 0 ? dot * seen(map, size, M, x, y, z, slack) : 0; s[3 * i] += c[0] * f + back[0] * g; s[3 * i + 1] += c[1] * f + back[1] * g; s[3 * i + 2] += c[2] * f + back[2] * g;
      }
    }
    await wait(); if (!alive()) return; if (k === 4 && !j.shown) { j.shown = true; show(5); } }
  j.shown = true; show(N);
}
let round = 0;
onmessage = async ({ data }) => {
  if (data.kind === 'set') { job = data; const j = job; await lamps(j, () => job === j); return; }
  if (!job || job.id !== data.id) return; const mine = ++round, j = job; await sky(j, data, () => job === j && round === mine);
};
