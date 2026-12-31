// Plotno i karta graficzna: zaklada je, pilnuje i stawia od nowa, gdy przegladarka zgubi obraz.
import * as THREE from 'three';
import { detale, prepare, readyDetail } from './look.js';
import { makeNoise } from './fluid.js';
import { load, sheets } from './world.js';
import { tier, mobile, fall, inspect, log, trying, oddech } from './tier.js';
import { gauge } from './gauge.js';
import { K } from './styl.js';

const wait = ms => new Promise(f => setTimeout(f, ms)), fault = (text, more) => Object.assign(new Error(text), more);
export const DIAG = new URLSearchParams(location.search).has('diagnoza');
/** Czasy i miernik dla `?diagnoza`. */
export const stats = { gauge: null, times: {}, card: '', lost: 0, state: 'start' };

/** Czeka, az karta skonczy to, co dostala. Zwraca `false`, gdy obraz przepadl. */
export function settled(gl) {
  return new Promise(f => {
    const s = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0), t = performance.now(); gl.flush();
    const look = () => { if (gl.isContextLost() || !s) return f(!gl.isContextLost()); if (gl.clientWaitSync(s, 0, 0) === gl.TIMEOUT_EXPIRED && performance.now() - t < 20000) return setTimeout(look, 4); gl.deleteSync(s); f(true); }; setTimeout(look, 0);
  });
}
/** Zdejmuje plotno i od razu oddaje jego pamiec, zamiast czekac, az zrobi to przegladarka. */
function scrap(canvas, renderer) {
  try { renderer?.dispose(); const gl = canvas.getContext('webgl2'); if (gl && !gl.isContextLost()) gl.getExtension('WEBGL_lose_context')?.loseContext(); } catch {} canvas.remove();
}

/** Zaklada nowe plotno w `pad` i wczytuje na karte obrazy; `tick` slyszy, jaka ich czesc juz jest. */
export async function forge(pad, tick) {
  for (;;) {
    // Znacznik mowi strazy grafiki w grze (web/index.html), ze to plotno ma wlasna opieke.
    const canvas = document.createElement('canvas'); canvas.dataset.swiat = ''; let why = ''; canvas.addEventListener('webglcontextcreationerror', e => { why = e.statusMessage; });
    // Na komputerze kontekst od razu zgodny z goglami: inaczej przegladarka gubi go i odtwarza przy wejsciu do VR. Telefon placilby za to pamiecia.
    const look = { antialias: tier.smooth, alpha: !mobile, powerPreference: 'high-performance' }, gl = canvas.getContext('webgl2', { ...look, depth: true, stencil: false, xrCompatible: !mobile });
    if (!gl) throw fault(why || 'brak WebGL 2', { code: /block/i.test(why) ? 'blocked' : 'none' });
    let renderer = null; const alive = () => { if (gl.isContextLost()) throw fault('obraz zgubiony przy wczytywaniu'); };
    try {
      alive(); const info = gl.getExtension('WEBGL_debug_renderer_info'); stats.card = `${gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER)}`;
      if (inspect(gl) && look.antialias !== tier.smooth) { scrap(canvas); continue; }
      if (DIAG) stats.gauge = gauge(gl);
      renderer = new THREE.WebGLRenderer({ canvas, context: gl, ...look }); alive();
      renderer.toneMapping = THREE.ACESFilmicToneMapping; if (K) K.ton(renderer); renderer.toneMappingExposure = 1.0; renderer.info.autoReset = false; renderer.setClearColor(0x000000, 1); renderer.debug.checkShaderErrors = DIAG || !mobile; pad.append(canvas);
      let t = performance.now(); await Promise.all([load(renderer, tick).catch(e => { throw gl.isContextLost() ? e : fault(`obrazy: ${e.message ?? 'nie pobrano'}`, { net: true }); }), ...['500', '600'].map(w => document.fonts.load(`${w} 20px Barlow`).catch(() => {}))]); stats.times.obrazy = performance.now() - t; alive();
      t = performance.now(); prepare(renderer); const clean = await readyDetail(renderer); alive(); for (const _ of detale(renderer, sheets())) { await oddech(); alive(); } clean(); makeNoise(renderer); await settled(gl); stats.times.faktury = performance.now() - t; alive();
      return renderer;
    } catch (e) { scrap(canvas, renderer); throw e; }
  }
}

/**
 * Utrzymuje swiat przy zyciu. `up(renderer)` buduje go na nowym plotnie, `down(again)` chowa to, co zostalo, a `fail(why)` mowi, ze sie nie da.
 * `mend(renderer)` probuje naprawic obraz na tym samym plotnie, gdy komputer tylko przelaczyl karte. `idle()` mowi, ze nikt teraz nie patrzy: wtedy utrata obrazu nie jest klopotem.
 */
export class Keeper {
  constructor(pad, { up, down, fail, mend, tick, idle = () => false }) { Object.assign(this, { pad, up, down, fail, mend, tick, idle }); this.tries = 0; }
  /** Nikt juz nie patrzy: plotno znika i oddaje pamiec, a `raise` postawi je od nowa. Wczytywanie w toku urywa sie na najblizszym postoju. */
  rest() {
    clearTimeout(this.later); if (this.busy) { this.halt = true; return; } const r = this.renderer; if (!r) return; this.renderer = null; clearTimeout(this.calm); clearTimeout(this.quiet); trying(false); this.down(true); this._scrap(r); stats.state = 'zwolniony';
  }
  /** Miejsce, w ktorym wczytywanie mozna przerwac. */
  pause() { if (this.halt) throw fault('przerwane', { code: 'halt' }); }
  _halted() { if (!this.halt) return false; this.halt = this.busy = false; trying(false); stats.state = 'zwolniony'; return true; }
  _scrap(r) { r.setAnimationLoop(null); scrap(r.domElement, r); }
  async raise() {
    this.halt = false; if (this.busy || this.renderer) return; this.busy = true; clearTimeout(this.later); let bad = 0;
    for (;;) {
      trying(true); stats.state = 'wczytuje'; let r = null;
      try {
        r = await forge(this.pad, this.tick); this.pause(); await this.up(r); this.pause(); const gl = r.getContext(), canvas = r.domElement; if (gl.isContextLost()) throw fault('obraz zgubiony przy budowaniu');
        canvas.addEventListener('webglcontextlost', () => this._lost(r)); this.renderer = r; this.busy = false; stats.state = 'działa';
        // Dopiero po chwili spokoju wiadomo, ze karta to udzwignela.
        clearTimeout(this.calm); this.calm = setTimeout(() => trying(false), 6000); clearTimeout(this.quiet); this.quiet = setTimeout(() => { this.tries = 0; }, 30000); return;
      } catch (e) {
        if (r) this._scrap(r); this.down(true); if (this._halted()) return;
        console.error(e); log(`${tier.name}: ${e.message ?? e}`); this.tries++; bad++;
        // Brak sieci to nie wina karty, a zablokowanej grafiki nie odblokuja kolejne proby.
        const code = e.net ? 'net' : e.code, lower = !code && fall('obraz się urwał przy wczytywaniu'); if (!code) stats.lost++;
        if (code === 'blocked' || !lower && bad >= (code === 'none' ? 3 : 4)) return this._over(code); await wait(Math.min(bad, 3) * 700); if (this._halted()) return;
      }
    }
  }
  _over(code) { trying(false); this.busy = false; stats.state = 'nie da się'; if (code === 'blocked') this.later = setTimeout(() => this.raise(), 125e3); this.fail(code); }
  async _lost(r) {
    if (r !== this.renderer || this.busy) return; this.renderer = null; this.halt = false; this.busy = true; stats.lost++; stats.state = 'zgubiony'; clearTimeout(this.calm); clearTimeout(this.quiet); const canvas = r.domElement, away = document.hidden; canvas.style.visibility = 'hidden'; log(`${tier.name}: obraz zgubiony${away ? ' w tle' : ''}`);
    // Komputer przenosi obraz miedzy kartami, na przyklad przy podlaczaniu gogli, i zaraz go oddaje.
    if (!mobile && !this.tries) { this.tries = 1; if (await Promise.race([new Promise(f => canvas.addEventListener('webglcontextrestored', () => f(true), { once: true })), wait(2500)]) && !r.getContext().isContextLost()) try { this.mend(r); canvas.style.visibility = ''; this.renderer = r; this.busy = false; stats.state = 'działa'; this.quiet = setTimeout(() => { this.tries = 0; }, 60000); if (this.halt) this.rest(); return; } catch (e) { console.error(e); } }
    this.down(false); this._scrap(r); this.halt ||= this.idle(); if (this._halted()) return;
    // Karte schowana w tle przegladarka oproznia sama, zeby zwolnic pamiec: to nie znaczy, ze swiat jest za ciezki.
    if (away) { if (document.hidden) await new Promise(f => { const seen = () => { if (!document.hidden) { document.removeEventListener('visibilitychange', seen); f(); } }; document.addEventListener('visibilitychange', seen); }); }
    else { this.tries++; if (!fall('obraz się urwał') && this.tries > 3) return this._over(); await wait(500 * this.tries); }
    if (this._halted()) return; this.busy = false; this.raise();
  }
}
