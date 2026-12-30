// Droga przez sale: gracz stuka w przyrzad po drugiej stronie pulpitu, a spacer prowadzi go dookola mebli.
const K = 0.16, R = 0.29;

/** Ile brakuje punktowi do najblizszego muru; ujemne: stoi w murze. Licza sie mury na wysokosci czlowieka stojacego na `y`. */
export function luz(mury, x, z, y) {
  let d = 9; for (const m of mury) { if (m.y1 < y + 0.34 || m.y0 > y + 1.8) continue; const dx = x - m.x, dz = z - m.z; if (m.r) { d = Math.min(d, Math.hypot(dx, dz) - m.r); continue; } const a = Math.abs(dx * m.c + dz * m.s) - m.hx, b = Math.abs(dz * m.c - dx * m.s) - m.hz; d = Math.min(d, a > 0 && b > 0 ? Math.hypot(a, b) : Math.max(a, b)); } return d;
}
/** Najkrotsza droga od `a` do `b` ([x, z]) po wolnej podlodze: lista zakretow razem z koncem albo `null`. `stoi(x, z)`: czy jest tam podloga. */
export function trasa(mury, a, b, y, stoi = () => true) {
  const znane = new Map(), klucz = (i, j) => i * 4096 + j, wolne = (x, z) => luz(mury, x, z, y) > R && stoi(x, z), pole = (i, j) => { const k = klucz(i, j); let v = znane.get(k); if (v === undefined) znane.set(k, v = wolne(a[0] + (i - 2048) * K, a[1] + (j - 2048) * K)); return v; };
  const prosto = (p, q) => { const L = Math.hypot(q[0] - p[0], q[1] - p[1]), n = Math.ceil(L / 0.08); for (let k = 1; k < n; k++) if (!wolne(p[0] + (q[0] - p[0]) * k / n, p[1] + (q[1] - p[1]) * k / n)) return false; return true; }; if (prosto(a, b)) return [b];
  const cel = [Math.round((b[0] - a[0]) / K) + 2048, Math.round((b[1] - a[1]) / K) + 2048], h = (i, j) => { const x = Math.abs(i - cel[0]), z = Math.abs(j - cel[1]); return Math.max(x, z) + 0.414 * Math.min(x, z); }, ile = new Map([[klucz(2048, 2048), 0]]), skad = new Map(), kopiec = [[h(2048, 2048), 2048, 2048]], gotowe = new Set();
  const wloz = e => { let i = kopiec.push(e) - 1; while (i) { const o = i - 1 >> 1; if (kopiec[o][0] <= e[0]) break; kopiec[i] = kopiec[o]; i = o; } kopiec[i] = e; }, wez = () => { const e = kopiec[0], q = kopiec.pop(); if (kopiec.length) { let i = 0; for (;;) { let c = 2 * i + 1; if (c >= kopiec.length) break; if (c + 1 < kopiec.length && kopiec[c + 1][0] < kopiec[c][0]) c++; if (kopiec[c][0] >= q[0]) break; kopiec[i] = kopiec[c]; i = c; } kopiec[i] = q; } return e; };
  for (let krok = 0; kopiec.length && krok < 9000; krok++) {
    const [, i, j] = wez(), k = klucz(i, j); if (gotowe.has(k)) continue; gotowe.add(k);
    if (Math.abs(i - cel[0]) < 2 && Math.abs(j - cel[1]) < 2) { // Droga po kratkach, a potem prostowanie: z kazdego zakretu do najdalszego punktu, ktory z niego widac.
      const l = [b]; for (let q = k; q !== undefined; q = skad.get(q)) l.push([a[0] + (Math.floor(q / 4096) - 2048) * K, a[1] + (q % 4096 - 2048) * K]); l.reverse(); const out = []; let p = 0; while (p < l.length - 1) { let q = l.length - 1; while (q > p + 1 && !prosto(l[p], l[q])) q--; out.push(l[q]); p = q; } return out; }
    for (let di = -1; di < 2; di++) for (let dj = -1; dj < 2; dj++) { if (!di && !dj || !pole(i + di, j + dj) || di && dj && (!pole(i + di, j) || !pole(i, j + dj))) continue; const q = klucz(i + di, j + dj), g = ile.get(k) + (di && dj ? 1.414 : 1); if (g < (ile.get(q) ?? 1e9)) { ile.set(q, g); skad.set(q, k); wloz([g + h(i + di, j + dj), i + di, j + dj]); } }
  } return null;
}
