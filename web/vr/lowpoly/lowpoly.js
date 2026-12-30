// Styl low-poly (`?styl=lowpoly`): ta sama elektrownia z oszczednych bryl o plaskich sciankach, w barwach realistycznego widoku 2D. Zadnych schodkow:
// rura ma osiem bokow, kopula i chlodnia po dwadziescia. Ten plik zbiera wszystko, o co pyta zwykly kod; bez dopisku w adresie nikt go nie wczytuje.
import { rysuj, ton } from './obraz.js';
import { wybierz } from './boki.js';
import * as cienie from './cienie.js';
import * as sale from './sale.js';
import * as sterownia from './sterownia.js';
import * as efekty from './efekty.js';

export { cienie, sale, sterownia, efekty, rysuj, ton };
export { uniforms, paleta, farba, latarnie, kinkiety, pory, niebo } from './paleta.js';
export { teren, skarpa, drzewa, przerzedz, klab } from './teren.js';

// ---- Bryly -----------------------------------------------------------------------------------------------------

/** Ile bokow ma okragla bryla o promieniu `r` (1 = 5 cm). Czworki, bo wtedy krawedz lezy dokladnie w plaszczyznie przekroju i sciana ma tam pelna grubosc. */
export const boki = (r, bylo) => Math.min(bylo, bylo <= 6 ? bylo : r < 5 ? 6 : r < 28 ? 8 : r < 125 ? 12 : r < 190 ? 16 : 20);
/** Obrys bryly obrotowej: zaokraglenie zostaje kilkoma scieciami, na duzych brylach drobniejszymi. */
const prosciej = (l, r) => l.length < 5 ? l : wybierz(l, r > 125 ? 15 : r > 28 ? 23 : 31, true, r * 0.62).map(i => l[i]);
/** Droga rury z kolankiem w trzech prostych odcinkach. */
function lamana(w) {
  const { p, t } = w, n = p.length, at = [0]; for (let i = 1; i + 1 < n; i++) { const a = t[at.at(-1)], b = t[i], c = t[i + 1], k = (u, v) => Math.acos(Math.min(1, u[0] * v[0] + u[1] * v[1] + u[2] * v[2])); if (k(a, b) > 0.5 || k(a, b) < 1e-3 && k(b, c) > 1e-3 || k(a, b) > 1e-3 && k(b, c) < 1e-3) at.push(i); } at.push(n - 1);
  return { ...w, p: at.map(i => p[i]), t: at.map(i => t[i]), s: at.map(i => w.s[i]), m: w.m && at.map(i => w.m[i]) };
}
/** Wolane przed kazda bryla z `solid.js`: zmienia tylko liczbe bokow i gestosc obrysu. */
export function oszczednie(co, a) {
  if (co === 'revolve') { const r = Math.max(...a[0].map(q => q[0])); a[0] = prosciej(a[0], r); a[2] = { ...a[2], n: boki(r, a[2]?.n ?? 32) }; }
  else if (co === 'cyl') a[4] = { ...a[4], n: boki(Math.max(a[2], a[4]?.r1 ?? 0), a[4]?.n ?? 12) };
  else if (co === 'tube') { a[0] = lamana(a[0]); a[3] = { ...a[3], n: boki(a[1], a[3]?.n ?? 12) }; }
  else if (co === 'ball') { const n = boki(a[1], a[3]?.n ?? 12); a[3] = { ...a[3], n, m: Math.min(a[3]?.m ?? 99, Math.max(4, n >> 1)) }; }
}

/** Klatka spaceru w srodku, zawsze przez obraz z poswiata. Noca, gdy lampy zgasly, `noc` rozjasnia ja tak samo jak zwykly wyglad. */
export function klatka(renderer, scene, camera, p, noc = 0) { ton(renderer); renderer.toneMappingExposure = 1 + noc; rysuj(renderer, scene, camera); }
