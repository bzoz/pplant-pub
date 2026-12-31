// Telefon: najpierw sama bryla, ktora udzwignie kazda karta, a potem stopien po stopniu reszta. Przed kazda rzecza strona zapisuje,
// co zaczyna. Gdy obraz zginie, wiadomo dlaczego: winny stopien zostaje wylaczony, a swiat wstaje bez niego. Nic nie jest wysylane.
import * as THREE from 'three';
import { tier, log, faults } from './tier.js';
import { Keeper, settled, stats, DIAG } from './forge.js';
import { gauge } from './gauge.js';
import { files, fill, hollow } from './world.js';
import { own } from './fluid.js';
import { shared } from './look.js';
import { solid, plain, blank, detail, pogoda, plamy, noise } from './soft.js';
import { tr } from './words.js';
import { materialSpaceru } from './otuliny.js';
import { K } from './styl.js';

const wait = ms => new Promise(f => setTimeout(f, ms)), fault = (text, more) => Object.assign(new Error(text), more), DAY = 864e5, KEY = 'elektrownia-3d-stopnie';
/** Zmiana numeru kasuje zakazy: po poprawce w kodzie warto sprobowac jeszcze raz. */
const VERSION = 2, CHROME = /Chrome\/(\d+)/.exec(navigator.userAgent)?.[1] ?? '';
/** Tyle spokoju potwierdza nowy i znany stopien, tyle trwa przerwa miedzy nowymi i tyle po utracie strona nie probuje niczego nowego: Chrome po dwoch utratach w dwie minuty wylacza grafike 3D calej domenie. */
const CALM = 3000, KNOWN = 250, REST = 500, QUIET = 130e3;

// ---- Pamiec prob -----------------------------------------------------------------------------------------------

const fresh = () => ({ version: VERSION, chrome: CHROME, card: '', ok: [], bad: {}, lost: [], times: {}, now: null, last: null });
let mem = fresh(); try { const m = JSON.parse(localStorage.getItem(KEY)); if (m?.lost) mem = { ...mem, ...m }; } catch {}
const save = () => { try { localStorage.setItem(KEY, JSON.stringify(mem)); } catch {} };
if (mem.version !== VERSION || mem.chrome !== CHROME) Object.assign(mem, { version: VERSION, chrome: CHROME, ok: [], bad: {} });
/** Stopnie, ktore teraz dzialaja. */
const on = new Set();
const banned = id => { const b = mem.bad[id]; return !!b && Date.now() - b.at < (b.n > 1 ? 30 : 1) * DAY; };
function ban(id, why) { mem.bad[id] = { at: Date.now(), n: (mem.bad[id]?.n ?? 0) + 1, why }; mem.ok = mem.ok.filter(k => k !== id); }
/** Zapisuje, co sie wlasnie zaczyna. */
function mark(step, part, phase) { mem.last = mem.now = { step, part, phase, at: Date.now() }; save(); }
function clear() { mem.now = null; save(); }
/** Obraz zginal. Zwraca, czy zostalo cos lzejszego. */
function lose(how, away = false) {
  const n = mem.now, id = n?.step ?? [...on].at(-1) ?? 'bryla'; mem.lost = [...mem.lost, { at: n?.at && how === 'strona' ? n.at : Date.now(), step: id, part: n?.part ?? '', phase: n?.phase ?? 'praca', how, away }].slice(-6); mem.now = null;
  // Obraz, ktory zginal, zanim cokolwiek narysowano, raz moze byc przypadkiem: przegladarka zmieniala karte albo zwalniala pamiec.
  const bare = n?.part === 'płótno', chance = bare && !mem.lost.slice(0, -1).some(q => q.part === 'płótno' && Date.now() - q.at < 6e5);
  let more = true; if (!away && !chance) { const small = id === 'bryla' && mini(); ban(small ? 'mini' : id, n?.phase ?? 'praca'); more = !small; } save(); return more;
}
const NAME = { bryla: 'bryła', plyny: 'płyny', ostrosc: 'ostrość' };
const mini = () => banned('bryla');
// Slad po probie, ktora nie skonczyla sie ani obrazem, ani wyjsciem ze strony: karta padla razem z cala strona.
if (tier.phone && mem.now) lose('strona');
if (tier.phone) { addEventListener('pagehide', clear); document.addEventListener('visibilitychange', () => { if (document.hidden) clear(); }); }

/** Trzy wiersze drobnym drukiem na ekran bledu i do `?diagnoza`: zwykly zrzut ma wystarczyc, zeby znalezc przyczyne. */
export function report(why = '') {
  const say = k => tr(NAME[k] ?? k), ago = t => { const s = Math.max(0, (Date.now() - t) / 1000); return s < 90 ? `${Math.round(s)} s` : s < 5400 ? `${Math.round(s / 60)} min` : s < 172800 ? `${Math.round(s / 3600)} h` : `${Math.round(s / 86400)} d`; }, at = q => [q.step, q.part, q.phase].filter(Boolean).map(say).join(' / ');
  const l = [`${tr('karta')}: ${stats.card || mem.card || '?'}`, `Chrome ${CHROME || '?'}, ${/Android [\d.]+/.exec(navigator.userAgent)?.[0] ?? navigator.platform}, ${innerWidth}×${innerHeight} ×${devicePixelRatio.toFixed(2)}, RAM ${navigator.deviceMemory ?? '?'} GB, ${tr('tryb')} ${tr(mini() ? 'mini' : tier.name)} v${VERSION}`];
  if (mem.last) l.push(`${tr('ostatni krok')}: ${at(mem.last)}, ${ago(mem.last.at)}`);
  l.push(`${tr('utraty')}: ${mem.lost.length}${mem.lost.slice(-3).map(q => `; ${ago(q.at)}: ${at(q)}${q.how ? ` (${tr(q.how)})` : ''}${q.away ? `, ${tr('w tle')}` : ''}`).join('')}`);
  const bad = Object.keys(mem.bad).filter(banned); l.push(`${tr('działa')}: ${mem.ok.map(say).join(', ') || '-'}; ${tr('wyłączone')}: ${bad.map(say).join(', ') || '-'}`);
  const t = Object.entries(mem.times).sort((a, b) => b[1] - a[1]).slice(0, 6); if (t.length) l.push(`${tr('czasy')} (ms): ${t.map(([k, v]) => `${k.split('/').map(say).join('/')} ${v}`).join(', ')}`);
  // Bez wlasnych utrat blokade spowodowala starsza wersja strony albo gra 2D z tej samej domeny.
  if (!mem.lost.length) for (const [t, s] of faults().slice(-3)) l.push(`${ago(t)}: ${s.slice(0, 90)}`); if (why) l.push(why); return l;
}

// ---- Ubieranie siatek ------------------------------------------------------------------------------------------

// Siatka na drugiej warstwie jest w scenie, ale kamera jej nie rysuje i karta nie kompiluje jej shaderow.
const show = (m, v) => { m?.layers.set(v ? 0 : 1); }, noisy = own({}).uNoise;
/** Rury, woda i reszta z `fluid.js` w kolejnosci, w ktorej dodaje je `plant.js`. */
const NAMES = ['rdzeń', 'rury', 'woda', 'lampki', 'krople', 'płomień', 'para'], solids = p => [['bryły', p.still, false], ['ruchome', p.moving, true], ...p.extra.filter(e => e?.mesh.visible).map(e => ['podwórze', e.mesh, false])];
/** Po kolejne `makeCore`...: nazwa i siatka. */
const fluids = p => { const known = new Set([p.still, p.moving, ...p.extra.map(e => e?.mesh), ...p.havoc.meshes]), l = p.body.children.filter(m => !known.has(m)); return l.map(m => [NAMES[p.kinds?.indexOf(m)] ?? 'płyn', m]); };
const smoke = p => [...fluids(p).filter(([n]) => n === 'płomień' || n === 'para'), ...p.havoc.meshes.map(m => ['wybuch', m])], wet = p => fluids(p).filter(([n]) => n !== 'płomień' && n !== 'para');
const around = w => (w.kind === 'land' ? [['rzeka', w.water], ['słupy', w.plain], ['przewody', w.lines], ['płot', w.fence], ['las', w.wood]] : w.kind === 'sea' ? [['drobiny', w.motes]] : []);
const haze = w => w.sky.material.uniforms.uHaze;
/** Material nieba, ziemi i wykopu: prosty na poczatku, a pelny od stopnia `teren`. Niebo ladu zostaje proste, tylko dostaje zdjecie. */
function ground(w, k, full) { const m = w[k], q = m.userData; q.full ??= m.material; if (k === 'sky' && w.kind === 'land' && full) return q.photo ??= plain('photo', q.full); return full ? q.full : q.plain ??= plain(k === 'slope' ? 'land' : k, q.full); }
const LANDS = [['niebo', 'sky'], ['ziemia', 'land'], ['skarpa', 'slope'], ['wykop', 'pit']];

/** Pomosty i rury spaceru w low-poly ida za stopniami tak jak bryly. Zwykly wyglad zostaje przy materiale z `otuliny.js`. */
export const skoraPomostow = p => (tier.phone && K ? materialSpaceru(p.c.M.floor, solid(false, on, haze(p.world))) : null);
const pomosty = p => (K && p.kladka ? [['pomosty', p.kladka]] : []);

/** Nowa elektrownia dostaje materialy i warstwy wedlug stopni, ktore juz dzialaja. */
export function dress(p) {
  if (!tier.phone) return; const w = p.world, full = on.has('teren');
  for (const [, k] of LANDS) { w[k].material = ground(w, k, full); show(w[k], on.has('bryla')); } show(w.bed, full); for (const m of [...w.dry.slice(3), w.motes]) show(m, on.has('okolica'));
  for (const [, m, moving] of [...solids(p), ...p.extra.filter(e => e && !e.mesh.visible).map(e => ['', e.mesh, false])]) { m.material.dispose(); m.material = solid(moving, on, haze(w)); show(m, on.has('bryla')); }
  for (const [, m] of pomosty(p)) { m.material.dispose(); m.material = skoraPomostow(p); }
  for (const [, m] of wet(p)) show(m, on.has('plyny')); for (const [, m] of smoke(p)) show(m, on.has('dym')); if (on.has('cienie')) p.light.shine(true);
}

// ---- Stopnie ---------------------------------------------------------------------------------------------------

/** Jedno rysowanie, po ktorym strona czeka, az karta skonczy. Czas zostaje w diagnozie. */
async function draw(a, step, part) { const r = a.renderer, t = performance.now(); r.info.reset(); r.render(a.scene, a.camera); if (!await settled(r.getContext())) throw fault('obraz zgubiony przy rysowaniu'); const ms = Math.round(performance.now() - t); mem.times[`${step}/${part}`] = ms; return ms; }
/** Jak `compileAsync` w three, ale nie zawiesza sie, gdy obraz zginie w polowie. */
async function compiled(r, look, a) {
  const gl = r.getContext(), l = [...r.compile(look, a.camera, a.scene)], from = performance.now(); for (;;) { await wait(4); if (gl.isContextLost()) throw fault('obraz zgubiony przy kompilacji'); if (l.every(m => r.properties.get(m).currentProgram?.isReady()) || performance.now() - from > 20000) return; }
}
/** Kompiluje material poza obrazem, potem pokazuje siatke i rysuje ja pierwszy raz, za kazdym razem z wpisem, co sie dzieje. */
async function reveal(a, step, part, m, material = m.material) {
  const r = a.renderer, gl = r.getContext(), look = new THREE.Mesh(m.geometry, material); look.isBatchedMesh = m.isBatchedMesh; look.isInstancedMesh = m.isInstancedMesh; if (m.isPoints || m.isLineSegments) Object.assign(look, { isMesh: false, isPoints: m.isPoints, isLineSegments: m.isLineSegments, isLine: m.isLine });
  if (look.isBatchedMesh) Object.assign(look, { _matricesTexture: null, _colorsTexture: null, _indirectTexture: null });
  mark(step, part, 'kompilacja'); const t = performance.now(); await compiled(r, look, a); mem.times[`${step}/${part}/${'kompilacja'}`] = Math.round(performance.now() - t);
  // Shader, ktorego karta nie przyjela, nie rysuje nic i nikt o tym nie mowi.
  for (const p of r.info.programs) if (!p.seen) { p.seen = true; if (!gl.getProgramParameter(p.program, gl.LINK_STATUS) && !gl.isContextLost()) throw fault(`shader ${part}: ${(gl.getProgramInfoLog(p.program) || gl.getShaderInfoLog(p.vertexShader) || gl.getShaderInfoLog(p.fragmentShader) || '?').trim().slice(0, 160)}`); }
  mark(step, part, 'rysowanie'); const was = m.material, seen = m.visible, put = material !== was; m.material = material; m.visible = true; show(m, true); const g = m.geometry, none = g.isInstancedBufferGeometry && !g.instanceCount; if (none) g.instanceCount = 1;
  const done = draw(a, step, part); m.visible = seen; if (none) g.instanceCount = 0; await done; if (put && was !== m.userData.full && was !== m.userData.plain) was.dispose();
}
async function pictures(a, step, list) { for (const f of list) { mark(step, f, 'pobieranie'); await fill([f], false); const t = files[f]; t.dispose(); t.needsUpdate = true; mark(step, f, 'obrazek'); a.renderer.initTexture(t); if (!await settled(a.renderer.getContext())) throw fault('obraz zgubiony przy wysyłaniu obrazka'); } }
const redo = async (a, step) => { for (const [n, m, moving] of solids(a.plant)) await reveal(a, step, n, m, solid(moving, on, haze(a.world))); for (const [n, m] of pomosty(a.plant)) await reveal(a, step, n, m, skoraPomostow(a.plant)); };

/** Kolejnosc od rzeczy najbezpieczniejszych. Kazdy stopien umie sie sam cofnac, bo po utracie swiat wstaje od nowa bez niego. */
const STEPS = {
  async ruch(a) { await redo(a, 'ruch'); },
  async faktury(a) { mark('faktury', '', 'pobieranie'); const t = K ? pogoda() : await detail(); mark('faktury', '', 'obrazek'); a.renderer.initTexture(t); if (K) a.renderer.initTexture(plamy()); if (!await settled(a.renderer.getContext())) throw fault('obraz zgubiony przy wysyłaniu faktur'); shared.uDetail.value = t; await redo(a, 'faktury'); },
  async teren(a) {
    const w = a.world; await pictures(a, 'teren', K ? ['mapa'] : ['niebo-dzien', 'niebo-zmierzch', 'mapa', 'trawa', 'laka']); // Niebo, trawe i drzewa w low-poly rysuja same shadery.
    for (const [n, k] of LANDS) { const m = ground(w, k, true); if (m.uniforms.uFine) m.uniforms.uFine.value = Math.log2(shared.uDetail.value.image.width); await reveal(a, 'teren', n, w[k], m); } if (w.kind === 'sea') await reveal(a, 'teren', 'dno', w.bed); show(w.bed, true);
  },
  async plyny(a) { noisy.value ??= noise(); for (const [n, m] of wet(a.plant)) await reveal(a, 'plyny', n, m); },
  async okolica(a) { const w = a.world; if (!K) await pictures(a, 'okolica', ['drzewa', 'drzewa-n']); for (const [n, m] of around(w)) await reveal(a, 'okolica', n, m); for (const m of [...w.dry.slice(3), w.motes]) show(m, true); },
  async cienie(a) { mark('cienie', 'mapa cienia', 'rysowanie'); a.plant.light.shine(true); await draw(a, 'cienie', 'mapa cienia'); await redo(a, 'cienie'); },
  async dym(a) { noisy.value ??= noise(); const back = a.plant.havoc.rig(); back(); for (const [n, m] of smoke(a.plant)) await reveal(a, 'dym', n, m); },
  async ostrosc(a) { mark('ostrosc', '', 'rysowanie'); tier.ratio = SHARP; a.sharp = null; a._size(); await draw(a, 'ostrosc', 'obraz'); },
};
const START = tier.ratio, SHARP = 2;

/** Pierwszy obraz: niebo, ziemia i bryly bez obrazkow, po jednej siatce. */
export async function first(a, tick) {
  on.add('bryla'); const l = [...LANDS.map(([n, k]) => [n, a.world[k]]), ...solids(a.plant)].filter(([, m]) => m.visible); for (const [, m] of l) show(m, false);
  a.plant.tick(0, 0); a.plant.aim(); let k = 0; for (const [n, m] of l) { await reveal(a, 'bryla', n, m); tick?.(++k / l.length); }
}
const frames = ms => new Promise(f => { const from = performance.now(); let n = 0, last = from; const look = t => { n++; last = t; if (t - from < ms) requestAnimationFrame(look); else f((last - from) / n); }; requestAnimationFrame(look); });
const watching = () => new Promise(f => { if (!document.hidden) return f(); const seen = () => { if (!document.hidden) { document.removeEventListener('visibilitychange', seen); f(); } }; document.addEventListener('visibilitychange', seen); });

/** Doklada stopnie, dopoki obraz zyje. `idle` mowi, ze gracz jest teraz w plaskiej grze: wtedy karta nie dostaje nic nowego. */
async function climb(a, r, alive, idle) {
  const gl = r.getContext(), ok = () => alive() && !gl.isContextLost(), good = id => { if (!mem.ok.includes(id)) mem.ok.push(id); delete mem.bad[id]; clear(); };
  const looking = async () => { await watching(); while (ok() && idle()) await wait(200); }, calm = async ms => { for (;;) { const t = await frames(ms); if (!ok() || !idle()) return t; clear(); await looking(); } };
  mark('bryla', '', 'spokój'); let pace = await calm(mem.ok.includes('bryla') ? KNOWN : CALM); if (!ok()) return; if (mini()) { good('mini'); return; } good('bryla');
  for (const [id, run] of Object.entries(STEPS)) {
    if (banned(id)) continue; const known = mem.ok.includes(id);
    if (!known) { const left = () => QUIET - (Date.now() - (mem.lost.filter(q => !q.away).at(-1)?.at ?? 0)); while (left() > 0) { await wait(Math.min(left(), 5000)); if (!ok()) return; } await wait(REST); }
    await looking(); if (!ok()) return; stats.state = `dokłada: ${id}`; on.add(id);
    try { await run(a); } catch (e) {
      // Karta, ktora wlasnie padla, najpierw odpowiada bzdurami, a dopiero po chwili przegladarka mowi, ze obraz zginal. Wpis zostaje, bo to on wskazuje winnego.
      await wait(600); if (!ok()) return; console.warn(id, e); on.delete(id); log(`${id}: ${e.message ?? e}`);
      // Brak sieci to nie wina karty: stopien wroci przy nastepnym otwarciu strony.
      if (!e.net) ban(id, String(e.message ?? e).slice(0, 80)); clear(); dress(a.plant); continue;
    }
    if (!ok()) return; await frames(KNOWN); mark(id, '', 'spokój'); const now = await calm(known ? KNOWN : CALM); if (!ok()) return;
    // Stopien, ktory dwa razy zwalnia i tak juz wolny obraz, nie jest wart swojej ceny.
    if (!known && !document.hidden && now > 90 && now > pace * 1.6) { log(`${id}: za wolno, ${Math.round(now)} ms`); ban(id, 'za wolno'); on.delete(id); clear(); if (id === 'ostrosc') { tier.ratio = START; a._size(); } if (id === 'cienie') a.plant.light.shine(false); dress(a.plant); continue; }
    pace = now; good(id);
  }
  stats.state = 'działa';
}

/** Plotno dla telefonu: bez wygladzania, przezroczystosci i dodatkow, ktorych sterowniki telefonow czesto nie dopilnowuja. */
async function found(pad) {
  on.clear(); tier.ratio = mini() ? 0.9 : START; tier.limit = mini() ? 30000 : 90000; shared.uDetail.value = blank();
  const was = mem.last; mark('bryla', 'płótno', 'zakładanie'); const canvas = document.createElement('canvas'); canvas.dataset.swiat = ''; let why = ''; canvas.addEventListener('webglcontextcreationerror', e => { why = e.statusMessage; });
  const o = { antialias: false, alpha: false, depth: true, stencil: false }, gl = canvas.getContext('webgl2', o); if (!gl) { mem.last = was; clear(); throw fault(why || 'brak WebGL 2', { code: /block/i.test(why) ? 'blocked' : 'none' }); }
  const get = gl.getExtension.bind(gl), SKIP = ['WEBGL_multi_draw', 'WEBGL_clip_cull_distance', 'WEBGL_multisampled_render_to_texture']; gl.getExtension = k => (SKIP.includes(k) ? null : get(k));
  try {
    const info = get('WEBGL_debug_renderer_info'); stats.card = mem.card = String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER) ?? mem.card); if (DIAG) stats.gauge = gauge(gl);
    const renderer = new THREE.WebGLRenderer({ canvas, context: gl, ...o }); renderer.toneMapping = THREE.ACESFilmicToneMapping; if (K) K.ton(renderer); renderer.info.autoReset = false; renderer.setClearColor(0x000000, 1); renderer.debug.checkShaderErrors = false; pad.append(canvas);
    await Promise.all([hollow(renderer), ...['500', '600'].map(w => document.fonts.load(`${w} 20px Barlow`).catch(() => {}))]); if (gl.isContextLost()) throw fault('obraz zgubiony przy wczytywaniu'); return renderer;
  } catch (e) { canvas.remove(); throw e; }
}

/** To samo, co `Keeper`, tylko ze zamiast calego swiata naraz stawia bryle, a potem ja ubiera. */
export class Climber extends Keeper {
  /** Zwykle wyjscie to nie awaria, wiec po przerwanej probie nie zostaje slad. */
  rest() { this.rested = this.renderer; super.rest(); clear(); }
  /** `again`: gracz sam prosi o jeszcze jedna probe. */
  async raise(again = false) {
    this.halt = false; if (this.busy || this.renderer) return; clearTimeout(this.later); if (again) { this.falls = 0; delete mem.bad.mini; save(); }
    if (banned('mini')) return this._over('weak'); this.busy = true; let r = null, bare = 0; stats.state = 'wczytuje';
    for (;;) try {
      this.tick?.(0); r = await found(this.pad); this.pause?.(); const a = await this.up(r); this.pause?.(); if (r.getContext().isContextLost()) throw fault('obraz zgubiony przy budowaniu');
      r.domElement.addEventListener('webglcontextlost', () => this._lost(r)); this.renderer = r; this.busy = false; stats.state = 'działa'; climb(a, r, () => this.renderer === r, this.idle).catch(e => console.error(e)).finally(() => { if (this.rested === r) clear(); }); return;
    } catch (e) {
      const gone = !!r?.getContext().isContextLost(); this._drop(r); r = null; this.down(true); if (this._halted?.()) { clear(); return; } console.error(e);
      const code = e.net ? 'net' : e.code; log(`${tier.name}: ${e.message ?? e}`); if (code === 'none' && ++bare < 3) { await wait(1500); continue; }
      if (code) { clear(); this.busy = false; return this._over(code, e.message); } return this._fall(gone ? 'obraz' : 'błąd', e.message);
    }
  }
  _drop(r) { if (!r) return; r.setAnimationLoop(null); try { const gl = r.getContext(); if (!gl.isContextLost()) { r.dispose(); gl.getExtension('WEBGL_lose_context')?.loseContext(); } } catch {} r.domElement.remove(); }
  async _lost(r) {
    if (r !== this.renderer) return; this.renderer = null; this.busy = true; stats.lost++; stats.state = 'zgubiony'; const away = document.hidden; r.domElement.style.visibility = 'hidden'; log(`${tier.name}: obraz zgubiony${away ? ' w tle' : ''}`); this.down(false); this._drop(r); this.halt ||= !!this.idle?.(); if (this._halted?.()) return;
    if (away) { lose('obraz', true); await watching(); this.busy = false; return this.raise(); } this._fall('obraz');
  }
  /** Winny stopien odpada, a reszta wstaje od nowa. Przy kazdej utracie odpada cos, wiec to sie musi skonczyc. */
  async _fall(how, why) { const more = lose(how); this.falls = (this.falls ?? 0) + 1; if (!more || this.falls > 9) { this.busy = false; return this._over('weak', why); } await wait(1200); await watching(); this.busy = false; if (this._halted?.()) return; this.raise(); }
  _over(code, why = '') {
    this.busy = false; stats.state = 'nie da się'; this.why = why;
    // Blokada sama mija po dwoch minutach. W grze odpowiedz `fail` odwoluje ten zegar: tam o nastepnej probie decyduje gracz.
    if (code === 'blocked' && (this.waits = (this.waits ?? 0) + 1) < 6) this.later = setTimeout(() => watching().then(() => this.raise()), 125e3); this.fail(code, report(why));
  }
}
