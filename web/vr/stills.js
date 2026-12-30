// Gdy przegladarka nie daje grafiki 3D: gotowe obrazy elektrowni dookola, ktore obraca sie palcem, wyjasnienie i droga do gry 2D.
import { tr } from './words.js';

const COUNT = 24, file = k => new URL(`./swiat/obrot/${String(k).padStart(2, '0')}.webp`, import.meta.url).href;
let box = null, at = 3;
function build(e) {
  box = document.createElement('div'); box.className = 'obrot'; box.setAttribute('role', 'img'); box.setAttribute('aria-label', tr('Elektrownia z lotu ptaka')); const all = [], tip = document.createElement('span'); tip.textContent = tr('Przesuń palcem, żeby obrócić'); box.append(tip); e.prepend(box);
  const show = () => { const k = ((Math.round(at) % COUNT) + COUNT) % COUNT; let best = null; for (let d = 0; d < COUNT && !best; d++) best = [all[(k + d) % COUNT], all[(k - d + COUNT) % COUNT]].find(i => i?.ok); for (const i of all) if (i) i.classList.toggle('tu', i === best); };
  const add = k => new Promise(f => { const i = all[k] = new Image(); i.alt = ''; i.draggable = false; i.onload = () => { i.ok = true; show(); f(); }; i.onerror = f; i.src = file(k); box.prepend(i); });
  // Najpierw jeden obraz, potem co drugi, a na koncu reszta: obracac mozna od razu.
  (async () => { await add(at); for (const s of [0, 1]) for (let k = s; k < COUNT; k += 2) if (k !== at) await add(k); })();
  let from = null; box.onpointerdown = q => { from = [q.clientX, at]; box.setPointerCapture(q.pointerId); tip.hidden = true; }; box.onpointermove = q => { if (from) { at = from[1] - (q.clientX - from[0]) / box.clientWidth * COUNT * 0.6; show(); } }; box.onpointerup = box.onpointercancel = () => { from = null; };
}
/** Zamienia zwykla zaslone (`#stan`) na obrazy z wyjasnieniem `text` i `more`; `lines` to diagnoza drobnym drukiem. */
export function stills(text, more, lines = []) {
  const e = document.querySelector('#stan'); if (!box) build(e); e.classList.add('widoki'); e.querySelector('p').textContent = text; e.querySelector('small').textContent = more;
  let a = e.querySelector('a'); if (!a) { a = document.createElement('a'); a.href = '../'; e.querySelector('button').after(a); } a.textContent = tr('Otwórz grę 2D'); a.hidden = new URLSearchParams(location.search).has('okno');
  let l = e.querySelector('pre'); if (!l) { l = document.createElement('pre'); e.append(l); } l.textContent = [`${tr('Dane dla autora, nic nie jest wysyłane:')}`, ...lines].join('\n');
}
