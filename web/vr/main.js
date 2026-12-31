// Strona widoku 3D: wczytuje model, ustawia swiat dookola i obsluguje ekran; gogle maja swoja czesc w `xr.js`.
import * as THREE from 'three';
import init, { Model, names, entry, english } from './model.js';
import { shared } from './look.js';
import { tier, mobile, log, oddech } from './tier.js';
import { Keeper, stats, DIAG } from './forge.js';
import { Climber, report } from './climb.js';
import { stills } from './stills.js';
import { listen, show } from './diag.js';
import { CUTS } from './plant.js';
import { Stage } from './stage.js';
import { Xr } from './xr.js';
import { tr, setEnglish, isEnglish } from './words.js';
import { STYL } from './styl.js';
import { WYGLADY, zapamietaj } from './wybor.js';
import { zHala } from './zgodnie.js';
import { wstecz, zeSpaceru } from './wstecz.js';

const plants = () => JSON.parse(names());
const $ = q => document.querySelector(q), query = new URLSearchParams(location.search);
/** Rysunek, z ktorym gra otworzyla te strone. Bez jej przycisku bylby to jakis dawny, wiec wtedy go nie widac. */
const DRAWN = 'widok-3d.txt', wanted = f => !f.endsWith(DRAWN) || query.get('plik') === DRAWN;
/** Jezyk wybrany przez gracza: ten sam klucz zapisuje gra (src/app.rs). */
const TONGUE = 'projekty/jezyk.txt';
/** Zapisy gry z tej samej przegladarki: projekty, kopie robocze i zaliczone zlecenia. Strona tylko je czyta. */
const saved = () => { try { return Object.entries(localStorage).filter(([k]) => /^projekty\/([^/]+\.json|kopia-\d+\.txt|zlecenie-\d+-zaliczone\.txt|widok-3d\.txt)$/.test(k)).sort(); } catch { return []; } };

/** Chwila odlozona na czas ponownego wczytania strony w drugim wygladzie. Dziala raz i krotko, zeby zwykle odswiezenie zaczynalo od poczatku. */
const POWROT = 'elektrownia-powrot';
function powrot() { try { const o = JSON.parse(sessionStorage.getItem(POWROT)); sessionStorage.removeItem(POWROT); return o && Date.now() - o.at < 60e3 ? o : null; } catch { return null; } }

/** Strona do samego ogladania: gotowe elektrownie, zapisy z gry i pliki. */
class App extends Stage {
  constructor(pad, wasm) { super(pad); this.wasm = wasm; }
  _set(model) { model.read = (S, n) => S.set(new Float32Array(this.wasm.memory.buffer, model.state(), n)); super._set(model); }
  room() { const box = $('#bok').getBoundingClientRect(), w = innerWidth, h = innerHeight, wide = box.width < w * 0.6, side = wide && box.height > h * 0.4 ? box.right + 14 : 0, low = wide ? 0 : h - box.top; return { x: 0, y: 0, w, h, free: [side, 0, w - side, h - low] }; }
  /** Do wyboru sa gotowe elektrownie, a za nimi te, ktore gracz zbudowal w grze albo wczytal z pliku. */
  shelf() { return [...plants().map((name, n) => ({ name, n })), ...this.mine]; }
  /** Hala paliwa: tak jak wybral gracz, a bez wyboru stoi tam, gdzie widok jest zgodny ze schematem (`zgodnie.js`). */
  _hala(at) { const n = this.shelf()[at]?.n; if (this.wola !== undefined || n === undefined) return this.wola ?? this.hall; return (this.hale ??= [])[n] ??= (m => { const L = JSON.parse(m.layout()); m.free(); return zHala(L); })(Model.ready(n, true)); }
  /** Pierwsza elektrownia strony: to samo co `show`, tylko z oddechem miedzy najdluzszymi obliczeniami. */
  async pierwsza(at, hall = this._hala(at)) { await oddech(); const m = Model.ready(this.shelf()[at].n, hall); await oddech(); await this.plant.gotuj(m.layout()); if (this.plant.layout) m.free(); else this.show(at, hall, this.kit, m); }
  show(at, hall = this._hala(at), kit = this.kit, gotowy = null) { if (at !== this.at) this.view.now ??= 'whole'; const s = this.shelf()[at], m = gotowy ?? (s.text ? Model.load(s.text) : Model.ready(s.n, hall)); if (!s.text && kit) m.equip(true); this._resume(m); this.name = s.name; this._set(m); this.at = at; this.hall = hall; this.kit = kit; this.own = !!s.text; this._page(); }
  open(text, file = '') { Model.load(text).free(); this.found([[file, text]]); this.show(plants().length + this.mine.findIndex(s => s.text === text)); }
  /** Pierwsza elektrownia po zmianie wygladu przejmuje odlozona chwile. */
  _resume(m) { const t = this.back?.chwila; if (!t) return; this.back.chwila = null; try { m.restore(t); } catch (e) { console.warn(e); } }
  /** Drugi wyglad wczytuje sie razem ze strona, wiec ona odswieza sie sama, a elektrownia, jej chwila i to, na co patrzy gracz, przechodza dalej. */
  zmien(styl) {
    if (styl === STYL) return; const { n, text, file } = this.shelf()[this.at], o = { at: Date.now(), n, text, file, hall: this.hall, wola: this.wola, kit: this.kit, pace: this.pace, wide: !document.body.classList.contains('zwiniete'), gaze: this.gaze(), chwila: this.plant.model.save() }; zapamietaj(styl);
    curtain(tr('Zmieniam wygląd…')); try { sessionStorage.setItem(POWROT, JSON.stringify(o)); } catch (e) { console.warn(e); } location.reload();
  }
  /** Zapis o tej nazwie w pamieci przegladarki albo w katalogu projekty. */
  where(file) { return this.mine.findIndex(s => s.file === `projekty/${file}` || s.file === file); }
  has(file) { return this.where(file) >= 0; }
  visit(file) { this.show(plants().length + this.where(file)); }
  /** Doklada elektrownie z gry otwartej w tej samej przegladarce, z katalogu projektow na tym komputerze albo z pliku. */
  found(files) {
    for (const [file, text] of files) if (wanted(file) && !this.mine.some(s => s.text === text && (s.file === file || !file.endsWith(DRAWN)))) { const s = this.mine.find(s => s.file === file); if (s) s.text = text; else this.mine.push({ file, text }); }
    this.sort(); this._page();
  }
  /** Nazwy podaje model, w jezyku strony. Najpierw zaliczone zlecenia, od najmniejszego. */
  sort() {
    const now = this.mine[this.at - plants().length], rank = { drawn: -1, order: 0, plan: 1, copy: 1 };
    this.mine = this.mine.flatMap(s => { const e = entry(s.file, s.text); return e ? [Object.assign(s, JSON.parse(e))] : s === now ? [s] : []; }).sort((a, b) => rank[a.kind] - rank[b.kind] || a.at - b.at);
    // Kopia robocza tego, co i tak jest na gorze jako rysunek z gry, bylaby druga taka sama pozycja.
    const drawn = this.mine.find(s => s.kind === 'drawn'); if (drawn) this.mine = this.mine.filter(s => s === now || s.kind !== 'copy' || !s.text.endsWith(drawn.text));
    if (now) this.at = plants().length + this.mine.indexOf(now);
  }
  choose(d) { const n = this.shelf().length; for (let k = 1; k <= n; k++) try { return this.show(((this.at + d * k) % n + n) % n); } catch (e) { if (typeof e !== 'string') console.warn(e); } }
}

// ---- Strona ----------------------------------------------------------------------------------------------------

function page(app) {
  const list = $('#elektrownia'), box = $('#przelaczniki'), slide = $('#ciecie'), card = $('#karta'), tip = $('#dymek'), canvas = $('#obraz'), power = $('#moc'), faults = $('#awarie'), shots = $('#ujecia');
  const words = () => { document.documentElement.lang = isEnglish() ? 'en' : 'pl'; document.title = tr('Elektrownia: widok 3D'); for (const e of document.querySelectorAll('[data-t]')) e.textContent = tr(e.dataset.t); $('#jezyk').textContent = isEnglish() ? 'PL' : 'EN'; $('#dzwiek').textContent = tr(app.sound.want ? 'Dźwięk: tak' : 'Dźwięk: nie'); $('#rada').textContent = tr(matchMedia('(pointer: coarse)').matches ? 'Palcem obracasz, dwoma przybliżasz. Dotknij elementu, żeby zobaczyć liczby.' : 'Przeciągnij, żeby obrócić, prawym przyciskiem przesuń. Kółko przybliża. Kliknij element, żeby zobaczyć liczby, a dwa razy, żeby podejść.'); };
  const fill = () => {
    const group = label => Object.assign(document.createElement('optgroup'), { label }), drawn = group(tr('Rysunek z gry')), done = group(tr('Zaliczone zlecenia')), mine = group(tr('Twoje projekty'));
    app.shelf().forEach((s, k) => (!s.text ? list : s.kind === 'drawn' ? drawn : s.kind === 'order' ? done : mine).append(new Option(s.kind === 'copy' ? `${s.name} (${tr('niezapisany')})` : s.name, k))); list.prepend(...[drawn].filter(g => g.children.length)); list.append(...[done, mine].filter(g => g.children.length));
  };
  $('#wyglad').append(...WYGLADY.map(([s, t]) => { const b = document.createElement('button'); b.dataset.t = t; b.className = s === STYL ? 'tak' : ''; b.onclick = () => app.zmien(s); return b; }));
  const make = (tag, props, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
  let key = '';
  app.page = () => {
    const k = `${isEnglish()}${app.mine.map(s => s.name).join('|')}`; if (k !== key) { key = k; words(); list.replaceChildren(); fill(); } list.value = app.at;
    const cuts = app.cuts(); if (box.dataset.k !== cuts.join() + isEnglish() + app.cutName('walls')) { box.dataset.k = cuts.join() + isEnglish() + app.cutName('walls'); box.replaceChildren(...cuts.map(c => { const b = document.createElement('button'); b.className = 'przelacznik'; b.role = 'switch'; b.dataset.c = c; b.append(tr(app.cutName(c)), document.createElement('i')); b.onclick = () => app.toggle(c); return b; })); }
    for (const b of box.children) b.setAttribute('aria-checked', app.plant.on[b.dataset.c]);
    if (document.activeElement !== slide || !slide.matches(':active')) slide.value = app.slide(); for (const b of document.querySelectorAll('#tempo button')) b.classList.toggle('tak', +b.dataset.v === app.pace);
    const still = app.plant.layout.still, moja = app.mine[app.at - plants().length]?.file.endsWith(DRAWN), duty = !moja ? '' : query.has('awaria') ? tr('Tu elektrownia pracuje od nowa, bez awarii. Twoja awaria czeka w grze.') : query.has('dyzur') ? tr('To jest twoja elektrownia do zwiedzania. Dyżur czeka w grze.') : ''; $('#stoi').textContent = [duty, still].filter(Boolean).join(' '); $('#stoi').hidden = !still && !duty; $('#tempo').hidden = $('#czas').hidden = !!still;
    const views = app.view.shots(), id = views.join() + isEnglish(); if (shots.dataset.k !== id) { shots.dataset.k = id; shots.replaceChildren(...views.map(([k, t]) => { const b = make('button', { textContent: tr(t), onclick: () => app.view.go(k) }); b.dataset.v = k; return b; })); } for (const b of shots.children) b.classList.toggle('tak', b.dataset.v === app.view.now);
    const tabs = app.tabs(); $('#zakladki').hidden = tabs.length < 2; for (const b of $('#zakladki').children) b.setAttribute('aria-selected', b.dataset.k === app.tab); $('#widok').hidden = app.tab !== 'cuts'; $('#sterowanie').hidden = app.tab !== 'control';
    $('#pora').hidden = app.world.kind !== 'land'; for (const b of $('#pora').children) b.classList.toggle('tak', b.dataset.v === app.world.key);
    $('#hala').setAttribute('aria-checked', app.hall); $('#hala').hidden = app.own; const M = app.plant.c.M; $('#oslona').setAttribute('aria-checked', !!app.kit); $('#oslona').hidden = app.own || !M.find('containment') || !!(M.hull || M.gas); app.news();
  };
  app.news = () => {
    const sum = JSON.parse(app.plant.model.summary()); $('#liczby').replaceChildren(...sum.map(([a, b]) => { const d = document.createElement('div'); d.append(Object.assign(document.createElement('span'), { textContent: a }), Object.assign(document.createElement('b'), { textContent: b })); return d; }));
    const c = app.control(); $('#zegar').textContent = app.clock().slice(tr('Czas').length + 1);
    if (app.tab === 'control') {
      const s = $('#scram'); s.textContent = tr(c.scram ? 'Pręty w rdzeniu' : 'SCRAM'); s.classList.toggle('juz', c.scram); s.hidden = $('#moce').hidden = !c.drives; $('#nowa').classList.toggle('tak', c.spent);
      if (!power.matches(':active')) power.value = (c.target - 0.05) / 0.95; $('#ile').textContent = `${Math.round(c.target * 100)}%, ${tr('jest')} ${Math.round(c.power * 100)}%`;
      const k = JSON.stringify(c.faults); if (faults.dataset.k !== k) { faults.dataset.k = k; const at = document.activeElement?.dataset.f; faults.replaceChildren(...c.faults.map(f => { const b = make('button', { textContent: f.name, className: f.on ? 'trwa' : '', disabled: f.off, onclick: () => app.fault(f.key) }); b.dataset.f = f.key; return b; })); if (at) faults.querySelector(`[data-f="${at}"]`)?.focus(); }
      $('#znak').textContent = app.hint(); $('#znak').hidden = !app.hint(); $('#zdarzenia').replaceChildren(...c.events.slice(0, 3).map(([t, s]) => make('li', {}, make('span', { textContent: t }), s)));
    }
    card.hidden = !app.focus || !!app.xr.mode; if (!card.hidden) { const i = app.info(app.focus.target); card.querySelector('h2').textContent = i.name; card.querySelector('p').textContent = i.about ?? ''; card.querySelector('dl').replaceChildren(...(i.rows ?? []).flatMap(([a, b]) => [Object.assign(document.createElement('dt'), { textContent: a }), Object.assign(document.createElement('dd'), { textContent: b })])); }
  };
  const note = s => { const e = $('#uwaga'); e.textContent = s; e.hidden = !s; clearTimeout(note.t); if (s) note.t = setTimeout(() => { e.hidden = true; }, 6000); };
  // Model sam mowi, co jest nie tak z plikiem. Do konsoli idzie tylko to, czego nie przewidzial.
  const guard = f => { try { f(); } catch (e) { if (typeof e !== 'string') console.error(e); note(`${tr('Tego pliku nie da się wczytać.')} ${typeof e === 'string' ? e : ''}`); } };
  app.note = note; app.guard = guard;
  // Na telefonie nowa elektrownia buduje sie sekunde albo dwie: najpierw widac napis, a dopiero potem rusza praca.
  const soon = f => { if (!tier.light) return f(); curtain(tr('Buduję elektrownię…')); requestAnimationFrame(() => setTimeout(() => { f(); requestAnimationFrame(() => curtain('')); }, 30)); };
  list.onchange = () => soon(() => { guard(() => app.show(+list.value)); app.page(); }); $('#hala').onclick = () => soon(() => guard(() => app.show(app.at, app.wola = !app.hall))); $('#oslona').onclick = () => soon(() => guard(() => app.show(app.at, app.hall, !app.kit)));
  $('#plik').onchange = async e => { const f = e.target.files[0]; if (f) { const s = await f.text(); guard(() => app.open(s, f.name)); } e.target.value = ''; }; $('#wczytaj').onclick = () => $('#plik').click();
  for (const b of $('#zakladki').children) b.onclick = () => app.setTab(b.dataset.k); $('#scram').onclick = () => app.scram(); $('#nowa').onclick = () => app.again(); power.oninput = () => app.setPower(+power.value);
  $('#cale').onclick = () => app.all(false); $('#przekroj').onclick = () => app.all(true); slide.oninput = () => app.setSlide(+slide.value); slide.ondblclick = () => app.setPlane(0); for (const b of document.querySelectorAll('#tempo button')) b.onclick = () => app.setPace(+b.dataset.v);
  for (const b of $('#pora').children) b.onclick = () => { app.was = null; app.setTime(b.dataset.v); };
  $('#dzwiek').onclick = () => { app.sound.set(!app.sound.want); words(); };
  $('#jezyk').onclick = () => { setEnglish(!isEnglish()); english(isEnglish()); try { localStorage.setItem(TONGUE, isEnglish() ? 'en' : 'pl'); } catch {} app.sort(); guard(() => app.show(app.at)); };
  // Na telefonie panel jest na dole i zaczyna zwiniety, zeby bylo widac elektrownie.
  const fold = v => { document.body.classList.toggle('zwiniete', v); $('#zwin').textContent = tr(v ? 'Więcej' : 'Mniej'); $('#zwin').setAttribute('aria-expanded', !v); }; fold(!app.back?.wide); $('#zwin').onclick = () => { fold(!document.body.classList.contains('zwiniete')); }; new ResizeObserver(() => app.frame(false)).observe($('#bok'));
  card.querySelector('button').onclick = () => app.select(null);
  addEventListener('dragover', e => { e.preventDefault(); $('#upusc').hidden = false; }); addEventListener('dragleave', e => { if (!e.relatedTarget) $('#upusc').hidden = true; });
  addEventListener('drop', async e => { e.preventDefault(); $('#upusc').hidden = true; const f = e.dataTransfer.files[0]; if (f) { const s = await f.text(); guard(() => app.open(s, f.name)); } });
  // Klikniecie to nacisniecie bez przeciagania; nad galka noza przeciaganie przesuwa ciecie.
  let down = null, many = 0;
  canvas.addEventListener('pointerdown', e => { many++; down = many === 1 ? [e.clientX, e.clientY] : null; });
  addEventListener('pointerup', e => { many = Math.max(0, many - 1); if (down && canvas.contains(e.target) && Math.hypot(e.clientX - down[0], e.clientY - down[1]) < 6) app.select(app.aimAt(e.clientX, e.clientY)); down = null; });
  addEventListener('pointercancel', () => { many = 0; down = null; });
  // Podwojne klikniecie podchodzi do elementu.
  canvas.addEventListener('dblclick', e => { const h = app.aimAt(e.clientX, e.clientY); if (h) { app.focus = null; app.select(h); app.view.go(null, false, h.target); } });
  canvas.addEventListener('pointermove', e => { if (e.pointerType === 'touch' || e.buttons) { tip.hidden = true; return; } const h = app.aimAt(e.clientX, e.clientY); app.hover(h); tip.hidden = !h; canvas.style.cursor = h ? 'pointer' : 'grab'; if (h) { tip.textContent = app.info(h.target).name; tip.style.transform = `translate(${Math.min(innerWidth - 220, e.clientX + 16)}px, ${e.clientY + 18}px)`; } });
  canvas.addEventListener('pointerleave', () => { tip.hidden = true; app.hover(null); });
  addEventListener('keydown', e => { if (e.target.matches('input, select') || app.walk?.on) return; const k = CUTS[+e.key - 1]; if (k && app.cuts().includes(k)) app.toggle(k); else if (e.key === ' ' && !e.target.matches('button')) { e.preventDefault(); app.setPace(app.pace ? 0 : 1); } else if (e.key === 'Escape') app.select(null); else if (e.key === 'Home') app.view.go('whole'); });
  addEventListener('resize', () => { tip.hidden = true; app.frame(); });
  // Przyciski gogli sa tylko wtedy, gdy przegladarka je zglasza. AR jest dla gogli, nie dla telefonow.
  const modes = async () => { const can = await Xr.modes(); $('#ar').hidden = !can.ar || mobile; $('#vr').hidden = !can.vr || mobile; }; modes(); navigator.xr?.addEventListener?.('devicechange', modes);
  for (const [q, k] of [['#vr', 'vr'], ['#ar', 'ar']]) $(q).onclick = () => app.xr.enter(k).catch(e => { console.error(e); app.xr.mode = null; note(tr('Nie udało się wejść do gogli.')); });
  $('#wejdz').onclick = e => { e.currentTarget.blur(); app.inside(); };
  // Przycisk Wstecz telefonu: ze spaceru do widoku z zewnatrz, potem zamyka karte i panel, a na koncu wraca do gry.
  wstecz(() => {
    if (zeSpaceru(app)) return true; if (app.xr.mode) { app.leave(); return true; } if (app.focus) { app.select(null); return true; } if (tier.phone && !document.body.classList.contains('zwiniete')) { fold(true); return true; }
    if (opener && !opener.closed) { opener.focus(); close(); return true; } note(tr('Naciśnij Wstecz jeszcze raz, żeby wyjść.')); return false;
  });
  // Program na komputerze jest osobnym oknem. Z gry w przegladarce wraca sie do jej karty, zamiast otwierac druga gre.
  $('#gra').hidden = query.has('okno'); $('#gra').onclick = e => { if (opener && !opener.closed) { e.preventDefault(); opener.focus(); close(); } };
}

/** Zaslona nad obrazem: napis, pasek postepu (0–1) albo przycisk. Pusty napis ja zdejmuje. */
function curtain(text, part = null, more = '', again = null) {
  const e = $('#stan'); e.hidden = !text; if (!text) return; e.querySelector('p').textContent = text; const s = e.querySelector('small'), b = e.querySelector('button'), i = e.querySelector('i');
  s.textContent = more; s.hidden = !more; e.classList.remove('widoki'); i.hidden = part === null; i.style.setProperty('--ile', part ?? 0); b.hidden = !again; b.textContent = tr('Spróbuj ponownie'); b.onclick = again;
}

function start() {
  if (DIAG) listen(); const began = performance.now();
  // Jezyk z adresu, potem wybrany przez gracza (wspolny z gra), a na koncu jezyk przegladarki: polski albo angielski.
  let chosen = null; try { chosen = localStorage.getItem(TONGUE); } catch {}
  setEnglish(query.has('en') || !query.has('pl') && (chosen ? chosen === 'en' : !/^pl\b/i.test(navigator.language)));
  let app = null, model = null, words = tr('Wczytuję…'); const step = p => curtain(words, p);
  const wasm = () => model ??= init().catch(e => { model = null; throw Object.assign(new Error(`model: ${e.message ?? e}`), { net: true }); }); wasm().catch(() => {});
  const keeper = new (tier.phone ? Climber : Keeper)($('#obraz'), {
    tick: p => step(0.6 * p),
    up: async renderer => {
      let t = performance.now(); const w = await wasm(); english(isEnglish()); t = performance.now(); const fresh = !app;
      if (fresh) { app = new App($('#obraz'), w); app.back = powrot(); app.stage(renderer); page(app); await oddech(); await open(app); await oddech(); } else app.stage(renderer);
      stats.times.budowa = performance.now() - t; t = performance.now(); await app.wake(p => step(0.65 + 0.35 * p)); stats.times.shadery = performance.now() - t; stats.times.razem ??= performance.now() - began;
      const { back } = app; app.back = null; if (back) app.plant.join(); let last = performance.now(), bad = 0; curtain(''); words = tr('Obraz się urwał. Wczytuję lżejszy widok…');
      window.diorama ??= { THREE, shared, Model, stats, tier, keeper, get wasm() { return app?.wasm; }, get app() { return app; }, get scene() { return app?.scene; }, get camera() { return app?.camera; }, get orbit() { return app?.orbit; }, get plant() { return app?.plant; }, get renderer() { return app?.renderer; } };
      renderer.setAnimationLoop((t, frame) => { const dt = Math.max(0, (t - last) / 1000); last = t; renderer.info.reset(); try { app.tick(Math.min(0.1, dt), frame, dt); bad = 0; } catch (e) { if (!bad++) { console.error(e); log(e.message ?? e); } } }); if (back?.gaze.walk) app.stroll(back.gaze.walk); return app;
    },
    down: again => { if (app) { app.xr?.mode && app.leave(); app.walk?.porzuc(); for (const n in app.sound.loops) app.sound.hold(n, 0); } if (!again) step(0); },
    fail: (why, lines) => {
      const [text, more] = { net: ['Nie udało się pobrać widoku 3D.', 'Sprawdź połączenie z internetem i spróbuj jeszcze raz.'], blocked: ['Przeglądarka na chwilę wyłączyła grafikę 3D na tej stronie.', 'Zamknij inne karty. Za dwie minuty strona spróbuje sama.'], weak: ['Ten telefon nie utrzymał widoku 3D.', 'Zostają zdjęcia elektrowni, a gra działa dalej.'], none: ['Przeglądarka nie potrafi wyświetlić grafiki 3D (WebGL 2).', 'Zamknij inne karty albo zaktualizuj przeglądarkę.'] }[why] ?? ['Nie udało się wyświetlić widoku 3D na tym urządzeniu.', 'Zamknij inne karty i aplikacje, żeby zwolnić pamięć, a potem spróbuj jeszcze raz.'];
      const again = () => { step(0); keeper.raise(true); }; curtain(tr(text), null, tr(more), again); if (tier.phone && why !== 'net') stills(tr(text), tr(why === 'blocked' ? 'Odśwież stronę z menu przeglądarki (⋮, a potem ↻), to włącza ją od razu. Za dwie minuty strona spróbuje też sama.' : more), lines);
    },
    // Karta moze zniknac na chwile takze zaraz po otwarciu strony, gdy przegladarka przenosi obraz na karte, do ktorej sa podlaczone gogle.
    mend: () => app.mend(),
  });
  if (DIAG) show(() => keeper.renderer?.getContext(), () => app?.load ? [...(tier.phone ? report() : []), `${Math.round(app.rate)} ${tr('kl/s')}, ×${app.sharp?.k ?? 1}, ${app.load.calls} ${tr('rysowań')}, ${Math.round(app.load.triangles / 1000)}k ${tr('trójkątów')}`] : []);
  step(0); keeper.raise(); if (tier.phone) share(keeper, () => { words = tr('Wczytuję…'); });
}
/** Telefon nie udzwignie dwoch obrazow 3D naraz: karta przegladarki, ktora gracz widzi, prosi druga (gra: web/index.html), zeby oddala swoj. */
function share(keeper, back) {
  const line = new BroadcastChannel('elektrownia-karta'), take = () => line.postMessage('3d'); let gave = false; take();
  line.onmessage = () => { if (document.hidden && (keeper.renderer || keeper.busy)) { gave = true; keeper.rest(); } };
  document.addEventListener('visibilitychange', () => { if (document.hidden) return; take(); if (gave) { gave = false; back(); keeper.raise(); } });
}
/** Elektrownia na poczatek. */
async function open(app) {
  const hour = { dzien: 'day', zmierzch: 'dusk', noc: 'night' }[query.get('pora')]; if (hour) app.world.key = hour;
  // Dopisek `?plik=` z przycisku w grze otwiera od razu te elektrownie. Gdy jej tu nie ma albo jest uszkodzona, stoi zwykla.
  const { back } = app; let file = back ? null : query.get('plik'); const seek = () => { if (file && app.has(file)) { const f = file; file = null; app.guard(() => app.visit(f)); } };
  const mine = () => app.found(saved()); mine(); if (back) app.guard(() => back.text ? app.open(back.text, back.file) : app.show(back.n, back.hall, back.kit)); seek(); addEventListener('focus', mine);
  if (!app.plant.layout) await app.pierwsza(Math.min(plants().length - 1, Math.max(0, +(query.get('n') ?? 0) || 0)), (app.wola = query.has('hala') || undefined));
  if (back) { app.wola = back.wola; app.pace = app.plant.pace = back.pace; app.regard(back.gaze); }
  // Serwer z tools/vr.py podaje projekty zapisane przez gre na tym komputerze.
  const local = /^(localhost|127\.0\.0\.1)$/.test(location.hostname) ? fetch('projekty.json').then(r => r.ok ? r.json() : []).catch(() => []) : Promise.resolve([]);
  local.then(l => { app.found(l); seek(); if (file) app.note(tr('Nie ma tu tej elektrowni. Strona widzi tylko gry z tej samej przeglądarki.')); });
}
start();
