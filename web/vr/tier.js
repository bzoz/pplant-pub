// Jak ciezki swiat udzwignie to urzadzenie. Slabsza karta dostaje lekki, a po kazdej utracie obrazu jeszcze lzejszy, i strona to pamieta. Telefon idzie stopniami.
import * as THREE from 'three';

const query = new URLSearchParams(location.search), agent = navigator.userAgent;
const HEADSET = /Quest|OculusBrowser|Pico/.test(agent);
/** Telefon albo tablet: karta graficzna ma malo pamieci i dzieli ja z cala przegladarka. */
export const mobile = !HEADSET && (/Android|iPhone|iPad|Mobile/.test(agent) || /Macintosh/.test(agent) && navigator.maxTouchPoints > 1);

const LEVELS = [
  // `dirs` kierunkow swiatla rozproszonego, z tego `burst` od razu; `wood` rozrzedza las; `air`: ile czastek, o ile wiekszych i najwyzej ile naraz.
  { name: 'pełny', light: false, ratio: 2, smooth: true, detail: 1024, shadow: 4096, probe: 1024, mask: 4096, plan: 3072, dirs: 72, burst: 72, wood: 1, limit: 340000, air: [1, 1, 2600], fine: true },
  { name: 'lekki', light: true, ratio: 1.5, smooth: true, detail: 512, shadow: 1536, probe: 512, mask: 1536, plan: 2048, dirs: 24, burst: 3, wood: 1.5, limit: 150000, air: [0.5, 1.2, 1100], fine: false },
  { name: 'najlżejszy', light: true, half: true, ratio: 1.25, smooth: false, detail: 256, shadow: 1024, probe: 256, mask: 1024, plan: 1024, dirs: 14, burst: 1, wood: 2.4, limit: 80000, air: [0.35, 1.3, 600], fine: false },
];
if (HEADSET) Object.assign(LEVELS[0], { detail: 512, shadow: 2048, plan: 2048, mask: 2048, burst: 12, sito: true }); else if (query.has('sito')) LEVELS[0].sito = true;
// Telefon ma wlasna droge: zaczyna od samej bryly, a reszte dokladaja stopnie z `climb.js`. `ratio` to rozdzielczosc na poczatek, a `cell` to bok kawalka makiety: wiekszy, bo kazdy kawalek rysuje tu osobne wywolanie.
const PHONE = LEVELS.push({ name: 'stopniami', phone: true, light: true, ratio: 1.25, smooth: false, detail: 256, shadow: 1024, probe: 1, mask: 1, plan: 1024, dirs: 14, burst: 0, wood: 1.9, limit: 90000, cell: 420, air: [0.35, 1.3, 600], fine: false }) - 1;
const LAST = PHONE - 1, KEPT = 'elektrownia-3d-tryb', FAULTS = 'elektrownia-3d-bledy', MONTH = 30 * 86400e3;
const read = k => { try { return JSON.parse(localStorage.getItem(k)); } catch { return null; } }, write = (k, v) => { try { if (v === null) localStorage.removeItem(k); else localStorage.setItem(k, JSON.stringify(v)); } catch {} };

/** Poziom, na ktorym teraz dziala swiat, i dlaczego. */
export const tier = { level: 0, why: '' };
const set = (n, why) => Object.assign(tier, { half: false, phone: false }, LEVELS[n], { level: n, why });

/** Ostatnie klopoty zostaja w przegladarce, zeby bylo je widac po dopisaniu `?diagnoza`. Nigdzie nie sa wysylane. */
export const faults = () => read(FAULTS) ?? [];
export function log(text) { const l = faults(); l.push([Date.now(), String(text).slice(0, 300)]); write(FAULTS, l.slice(-8)); }

const asked = { pelny: 0, lekki: 1, najlzejszy: 2, telefon: PHONE }[query.get('tryb')], kept = read(KEPT);
if (asked !== undefined) set(asked, 'z adresu');
else if (mobile) set(PHONE, 'telefon albo tablet');
else {
  let n = 0, why = 'komputer'; if (HEADSET) why = 'gogle'; else if (navigator.deviceMemory <= 4) { n = 1; why = 'mało pamięci'; }
  if (kept && Date.now() - kept.at < MONTH && kept.level > n && kept.level <= LAST) { n = kept.level; why = kept.why; }
  set(n, why);
}
/** Schodzi o poziom nizej i zapamietuje to. Zwraca, czy jest po co probowac dalej. Pierwsza utrata po wejsciu niczego nie obniza: bywa, ze karta dopiero sie budzi. */
let lost = false;
export function fall(why) { if (!lost) return lost = true; const more = tier.level < LAST; set(Math.min(LAST, tier.level + 1), why); write(KEPT, { level: tier.level, at: Date.now(), why }); return more; }
/** Proby zapisuje tylko telefon, i to dokladniej (`climb.js`); na komputerze nie ma czego pilnowac. */
export const trying = () => {};

/** Karta, ktora nie udzwignie pelnego swiata, choc urzadzenie na to nie wyglada. Zwraca, czy poziom sie zmienil. */
export function inspect(gl) {
  if (asked !== undefined || tier.phone || tier.level === LAST) return false; const e = gl.getExtension('WEBGL_debug_renderer_info'), card = String(gl.getParameter(e ? e.UNMASKED_RENDERER_WEBGL : gl.RENDERER));
  if (/SwiftShader|llvmpipe|softpipe|Basic Render|Software/i.test(card)) { set(LAST, 'obraz liczy procesor, a nie karta'); return true; }
  if (tier.level === 0 && (gl.getParameter(gl.MAX_TEXTURE_SIZE) < 8192 || /Mali|Adreno|PowerVR|VideoCore|Xclipse/i.test(card) && !HEADSET)) { set(1, 'słabsza karta graficzna'); return true; }
  return false;
}

/** Material z shaderami; na lzejszych poziomach dostaje znacznik LITE, a bez wygladzania krawedzi takze HARD. */
export class Shader extends THREE.ShaderMaterial {
  constructor(o) { super({ ...o, defines: { ...o.defines, ...(tier.light && { LITE: 1 }), ...(!tier.smooth && { HARD: 1 }) } }); }
}
/** Oddaje watek przegladarce na chwile miedzy dlugimi obliczeniami. */
export const oddech = () => new Promise(r => setTimeout(r));
