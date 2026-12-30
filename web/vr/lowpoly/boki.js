// Ktore punkty lamanej zostaja, gdy zaokraglenie ma sie stac kilkoma prostymi: ostre rogi i konce dlugich odcinkow zawsze, a miedzy nimi luk dzieli sie po rowno.
// Luk liczony od konca daje te same punkty, wiec wewnetrzna i zewnetrzna sciana zbiornika lamia sie w tych samych miejscach.
const kat = (a, b, c) => { const u = a.map((v, i) => b[i] - v), v = b.map((q, i) => c[i] - q), L = Math.hypot(...u) * Math.hypot(...v); return L < 1e-12 ? 0 : Math.acos(Math.min(1, Math.max(-1, u.reduce((s, q, i) => s + q * v[i], 0) / L))); };
/** Numery punktow `P`, ktore zostaja. `lim`: ile stopni moze skrecic luk miedzy sasiednimi; `petla`: ostatni punkt laczy sie z pierwszym; `dl`: jak dlugi moze byc odcinek lagodnego luku. */
export function wybierz(P, lim, petla = false, dl = Infinity) {
  const m = P.length; if (m < 3) return P.map((_, i) => i); const d = (i, j) => Math.hypot(...P[i].map((v, k) => v - P[j][k])), w = i => (i + m) % m, T = P.map((p, i) => !petla && (i === 0 || i === m - 1) ? 9 : kat(P[w(i - 1)], p, P[w(i + 1)]) * 180 / Math.PI);
  const staly = i => { if (T[i] > 34) return true; const a = d(i, w(i - 1)), b = d(i, w(i + 1)); return T[i] > 0.4 && (a > 2.4 * b || b > 2.4 * a); }, S = P.map((_, i) => !petla && (i === 0 || i === m - 1) || staly(i)); if (!S.includes(true)) S[0] = true;
  const st = S.flatMap((v, i) => v ? [i] : []), out = []; for (let k = 0; k < st.length; k++) {
    const a = st[k], b = k + 1 < st.length ? st[k + 1] : petla ? st[0] + m : a; out.push(a); const n = b - a; if (n < 2) continue; let suma = 0, L = 0; for (let i = a + 1; i < b; i++) suma += T[w(i)]; for (let i = a; i < b; i++) L += d(w(i), w(i + 1)); const t = suma * (n / (n - 1)), ile = Math.max(1, Math.min(n, Math.max(Math.ceil(t / lim - 0.02), t > 4 ? Math.round(L / dl) : 1))); for (let j = 1; j < ile; j++) out.push(w(a + Math.round(j * n / ile)));
  } return [...new Set(out)].sort((x, y) => x - y);
}
/** Kolumny obrotu: `n` bokow zmniejsza sie do ok. `cel`, w miare mozliwosci po rowno. */
export function kolumny(n, cel) {
  if (n <= cel) return Array.from({ length: n + 1 }, (_, i) => i); let best = 0; for (let k = Math.max(4, Math.floor(cel * 0.74)); k <= cel * 1.34; k++) if (n % k === 0 && (!best || Math.abs(k - cel) < Math.abs(best - cel))) best = k; const k = best || cel; return Array.from({ length: k + 1 }, (_, i) => Math.round(i * n / k));
}
