// Mapka „tu jestes”: te same budynki i maszyny co na rysunku 2D, a nad nimi, czyli z tylu, korytarz i nastawnia. Strzalka pokazuje, gdzie stoi gracz i dokad patrzy.
// Gora mapki to tyl elektrowni, dol to przod, skad oglada sie rysunek. Dotkniecie czesci przenosi do tej sali.
import { tr, dopisz } from '../words.js';
dopisz({ 'Mapka': 'Map', 'Schowaj mapkę': 'Hide the map', 'Pokaż mapkę': 'Show the map' });
const STYL = `
#spacer .mapka { position: absolute; left: 12px; top: 62px; width: 264px; padding: 8px 10px; border-radius: 14px; background: rgba(11, 23, 48, .88); pointer-events: auto; } body.panel #spacer > .mapka { display: none; } #spacer .mapka.zwinieta { width: auto; padding: 0; background: none; } #spacer .mapka.zwinieta svg { display: none; }
#spacer .mapka button.schowaj { position: absolute; right: 6px; top: 6px; min-height: 30px; padding: 0 9px; font-size: 13px; z-index: 1; } #spacer .mapka.zwinieta button.schowaj { position: static; min-height: 40px; padding: 0 14px; font-size: inherit; }
#spacer .lista .mapka { position: static; width: auto; padding: 0; background: none; border-radius: 0; } #spacer .lista .mapka button.schowaj { display: none; }
#spacer .mapka svg { display: block; width: 100%; height: auto; overflow: visible; } #spacer .mapka :is(path, rect, line) { vector-effect: non-scaling-stroke; } #spacer .mapka text { fill: #c6d2ea; font-weight: 500; pointer-events: none; }
#spacer .mapka .mur { fill: #1c2f59; stroke: #5b75ad; stroke-width: 1.2; } #spacer .mapka g[data-sala] { cursor: pointer; } #spacer .mapka g[data-sala]:hover .mur { fill: #2a437b; } #spacer .mapka g.tu .mur { fill: #35559a; stroke: #ffd23f; stroke-width: 2; }
#spacer .mapka .bok { fill: #14233f; stroke: #35476f; } #spacer .mapka .grunt { fill: #22312c; stroke: none; } #spacer .mapka g.tu .grunt { fill: #3c5a43; } #spacer .mapka .woda { fill: #2f7fe0; } #spacer .mapka g:hover > .woda { fill: #5aa2f5; } #spacer .mapka .drzwi { stroke: #7f97c9; stroke-width: 3; } #spacer .mapka .maszyny { pointer-events: none; }
#spacer .mapka .ja { pointer-events: none; fill: #ffd23f; stroke: #0b1730; stroke-width: 1.5; }`;
const NS = 'http://www.w3.org/2000/svg', el = (t, a = {}, ...k) => { const e = document.createElementNS(NS, t); for (const n in a) e.setAttribute(n, a[n]); e.append(...k); return e; };
const clamp = (v, a, b) => Math.min(b, Math.max(a, v)), mix = (a, b, t) => a + (b - a) * t;
const PRZOD = 95, KOR = 105, LUZ = 60, NAST = [400, 130];

export class Mapka {
  constructor(hud) {
    this.hud = hud; this.sp = hud.sp; if (!document.querySelector('#mapka-styl')) document.head.append(Object.assign(document.createElement('style'), { id: 'mapka-styl', textContent: STYL }));
    this.box = Object.assign(document.createElement('div'), { className: 'mapka', hidden: true }); this.guzik = Object.assign(document.createElement('button'), { type: 'button', className: 'schowaj' }); this.box.append(this.guzik); let z = false; try { z = localStorage.getItem('elektrownia-mapka') === '0'; } catch {} this.zwin(z);
    this.guzik.onclick = () => { this.guzik.blur(); this.zwin(!this.zwinieta); try { localStorage.setItem('elektrownia-mapka', this.zwinieta ? '0' : '1'); } catch {} };
    this.box.addEventListener('click', e => { if (this.model && e.target.closest?.('svg')) return this._klik(e); const { sala: s, miejsce: m } = e.target.closest?.('[data-sala]')?.dataset ?? {}; if (!s) return; hud.lista(false); this.sp.skocz(s, m ?? (s === 'teren' ? 'drzwi' : 'wejscie')); });
  }
  zwin(v) { this.zwinieta = v; this.box.classList.toggle('zwinieta', v); this.podpis(); }
  podpis() { this.guzik.textContent = this.zwinieta ? tr('Mapka') : '×'; this.guzik.title = tr(this.zwinieta ? 'Pokaż mapkę' : 'Schowaj mapkę'); this.guzik.setAttribute('aria-label', this.guzik.title); }
  /** Na wezszym ekranie mapka jest tylko w oknie „Miejsca”, zeby nie zaslaniala przyciskow, paska z godzina ani komunikatow, ktore leza na srodku u gory. */
  get mala() { const f = this.sp.app.field; return !!f && (f.w < 1200 || f.h < 480); }
  /** To, co mapka wklada na poczatek okna „Miejsca”. */
  wOknie() { this.uloz(); return this.svg && this.mala ? [this.box] : []; }

  // ---- Rysunek -----------------------------------------------------------------------------------------------------
  /** Rysuje elektrownie od nowa, gdy zmienil sie projekt, sala albo jezyk. */
  uloz() {
    const s = this.sp, c = s.app.plant?.c, p = s.plan; if (c && s.teren?.kladki) return this._model(c); this.model = null; if (!c || !p?.korytarz) { this.svg?.remove(); this.svg = this.dla = null; return; } const id = [s.tu, tr('Nastawnia')].join(); if (this.dla === c && this.wg === p && this.id === id) return; const nowa = this.dla !== c || this.wg !== p; this.id = id; this.podpis();
    if (!nowa) { for (const g of this.svg.querySelectorAll('[data-sala]')) g.classList.toggle('tu', g.dataset.sala === s.tu); this.nast.textContent = tr('Nastawnia'); return; }
    this.dla = c; this.wg = p; const I = c.M.items, znajdz = (...k) => I.find(i => k.includes(i.kind)), dom = k => c.houses.find(h => h.kind === k), strona = s.dane.strona, kopula = !c.boxed && znajdz('containment'), rdzen = znajdz('vessel', 'pool', 'core');
    // Ktory budynek jest ktora sala: [x0, x1, y0, y1].
    const pole = h => [h.x0, h.x1, h.low || 0, h.top], hala = dom('hall'), O = this.obszary = {}; if (p.maszynownia && hala) O.maszynownia = pole(hala); const r = kopula ? null : dom('reactor') ?? c.houses.find(h => h !== hala) ?? hala; O.reaktor = kopula ? [kopula.x0, kopula.x1, kopula.y0 - 20, kopula.y1] : r ? pole(r) : [rdzen.x0 - 60, rdzen.x1 + 60, 0, rdzen.y1 + 80];
    if (p.basen) { const st = znajdz('store'), a = c.houses.filter(h => h.kind === 'annex' && !h.low).find(h => strona > 0 ? h.x1 < kopula?.cx : h.x0 > kopula?.cx); O.basen = a ? pole(a) : st ? [st.x0 - 30, st.x1 + 30, 0, st.y1 + 60] : strona > 0 ? [O.reaktor[0] - 230, O.reaktor[0] + 12, 0, 380] : [O.reaktor[1] - 12, O.reaktor[1] + 230, 0, 380]; }
    // W BWR i RBMK basen jest w hali reaktora, jak na rysunku: od strony dalszej od turbiny. Projekt bez basenu tez ma go w sali, wiec mapka rysuje go zawsze.
    let woda = null; if (!p.basen && ['bwr', 'rbmk'].includes(s.dane.kind)) { const st = znajdz('store'), [a, b, y0, y1] = O.reaktor, e = znajdz('containment') ?? rdzen, d = (b - a) * 0.03, m = Math.min((strona > 0 ? e.x0 - a : b - e.x1) - 2 * d, (b - a) * 0.26), x = strona > 0 ? a + d : b - d - m; woda = st ? [st.x0, st.x1, st.y0, st.y1] : [x, x + m, mix(y0, y1, 0.22), mix(y0, y1, 0.56)]; }
    const wieza = I.filter(i => i.kind === 'tower'), wsz = [...Object.values(O), ...c.houses.map(pole), ...wieza.map(i => [i.x0, i.x1, 0, i.y1])], X0 = Math.min(...wsz.map(q => q[0])), X1 = Math.max(...wsz.map(q => q[1])), H = Math.max(...wsz.map(q => q[3]));
    // Skala: rysunki maja rozne wielkosci, a napis i strzalka maja byc zawsze takie same.
    const k = this.k = (X1 - X0) / 1500, gora = H + LUZ * k, W = this.W = { X0, X1, H, k, kor: [gora, gora + KOR * k], y: v => -v }; const rect = (x0, x1, y0, y1, cl, o = {}) => el('rect', { x: x0, y: -y1, width: Math.max(1, x1 - x0), height: Math.max(1, y1 - y0), class: cl, ...o });
    // Gdzie na mapce wypadaja drzwi korytarza: przy srodku swojej hali, a do hali turbin od strony reaktora.
    const m = strona, brzeg = m > 0 ? 0 : 1, wx = { basen: O.basen && (O.basen[0] + O.basen[1]) / 2, reaktor: (O.reaktor[0] + O.reaktor[1]) / 2, sluza: (O.reaktor[0] + O.reaktor[1]) / 2, maszynownia: O.maszynownia && mix(O.maszynownia[brzeg], O.maszynownia[1 - brzeg], 0.12) }, kor = p.korytarz, L = kor.o.L, w = kor.o.wyjscia, punkty = w.filter(q => wx[q.do] !== undefined).map(q => [q.x, wx[q.do]]);
    const koniec = O.maszynownia ? mix(O.maszynownia[brzeg], O.maszynownia[1 - brzeg], 0.36) : clamp(wx.reaktor + m * 420 * k, X0, X1); this.kotwy = [[0, O.basen ? O.basen[brzeg] : O.reaktor[brzeg]], ...punkty, [L, koniec]].sort((a, b) => a[0] - b[0]); const naMapie = this.naMapie = x => { const l = this.kotwy; let i = 1; while (i < l.length - 1 && x > l[i][0]) i++; const [a, b] = [l[i - 1], l[i]]; return mix(a[1], b[1], clamp((x - a[0]) / (b[0] - a[0]), 0, 1)); };
    const g = (sala, ...d) => el('g', { 'data-sala': sala, class: sala === s.tu ? 'tu' : '' }, ...d), [ky0, ky1] = W.kor, kx = [this.kotwy[0][1], koniec].sort((a, b) => a - b), xn = naMapie(w.find(q => q.do === 'sterownia').x), nw = NAST[0] * k, nh = NAST[1] * k, vh = H + (PRZOD + LUZ + KOR + NAST[1] + 24) * k;
    this.svg?.remove(); this.nast = el('text', { x: xn, y: -(ky1 + 16 * k + nh / 2), 'text-anchor': 'middle', 'dominant-baseline': 'central', 'font-size': 62 * k }); this.nast.textContent = tr('Nastawnia'); this.nastX = [xn - nw / 2, xn + nw / 2, ky1 + 16 * k, ky1 + 16 * k + nh];
    const kop = kopula && (([a, b, y0, y1]) => { const q = Math.min((b - a) / 2, (y1 - y0) * 0.45); return el('path', { class: 'mur', d: `M${a} ${-y0} V${-(y1 - q)} Q${a} ${-y1} ${(a + b) / 2} ${-y1} Q${b} ${-y1} ${b} ${-(y1 - q)} V${-y0} Z` }); })(O.reaktor), lacz = (sala, x, y) => el('line', { class: 'drzwi', x1: x, x2: x, y1: -y, y2: -ky0 });
    const zajete = [O.maszynownia, O.basen, kopula ? null : O.reaktor].filter(Boolean).map(q => q[0]), reszta = c.houses.filter(h => !zajete.includes(h.x0)).map(h => rect(h.x0, h.x1, h.low || 0, h.top, 'mur bok'));
    this.ja = el('path', { class: 'ja', d: 'M0 -62 L44 46 L0 22 L-44 46 Z' }); this.svg = el('svg', { viewBox: `${X0 - 12 * k} ${-(H + (LUZ + KOR + NAST[1] + 24) * k)} ${X1 - X0 + 24 * k} ${vh}`, 'aria-hidden': 'true' },
      g('teren', rect(X0 - 12 * k, X1 + 12 * k, -PRZOD * k, 0, 'grunt')), ...wieza.map(i => el('path', { class: 'mur bok', d: `M${i.x0} 0 Q${mix(i.x0, i.x1, 0.26)} ${-i.y1 * 0.62} ${mix(i.x0, i.x1, 0.2)} ${-i.y1} H${mix(i.x0, i.x1, 0.8)} Q${mix(i.x0, i.x1, 0.74)} ${-i.y1 * 0.62} ${i.x1} 0 Z` })), ...reszta,
      ...(O.basen ? [lacz('basen', wx.basen, O.basen[3]), g('basen', rect(...O.basen, 'mur'))] : []), ...(O.maszynownia ? [lacz('maszynownia', wx.maszynownia, O.maszynownia[3]), g('maszynownia', rect(...O.maszynownia, 'mur'))] : []),
      ...(p.sluza ? [g('sluza', rect(wx.sluza - 34 * k, wx.sluza + 34 * k, O.reaktor[3] - 20, ky0, 'mur'))] : [lacz('reaktor', wx.reaktor, O.reaktor[3])]), g('reaktor', kop || rect(...O.reaktor, 'mur')), this._maszyny(I, O, k), ...(woda ? [el('g', { 'data-sala': 'reaktor', 'data-miejsce': 'basen' }, rect(...woda, 'woda'))] : []), g('korytarz', rect(...kx, ky0, ky1, 'mur')), el('line', { class: 'drzwi', x1: xn, x2: xn, y1: -ky1, y2: -(ky1 + 16 * k) }), g('sterownia', rect(...this.nastX, 'mur')), this.nast, this.ja);
    this.box.append(this.svg); this.bylo = '';
  }
  /** Spacer po modelu: mapka jest tym samym przekrojem co schemat, a kropki to miejsca, do ktorych mozna sie przeniesc. */
  _model(c) {
    const s = this.sp, t = s.teren, id = [s.tu, tr('Nastawnia'), t.miejsca.length].join(); if (this.dla === c && this.model === t.kladki && this.id === id) return; this.dla = c; this.wg = null; this.model = t.kladki; this.id = id; this.podpis(); const I = c.M.items, H = c.houses.filter(h => !h.low), w = I.filter(i => i.kind === 'tower'), wsz = [...H.map(h => [h.x0, h.x1, h.top]), ...w.map(i => [i.x0, i.x1, i.y1])], X0 = Math.min(...wsz.map(q => q[0])), X1 = Math.max(...wsz.map(q => q[1])), k = this.k = (X1 - X0) / 1500, hala = H.find(h => h.kind === 'hall') ?? H[0], top = Math.max(...wsz.map(q => q[2]));
    const rect = (x0, x1, y0, y1, cl, o = {}) => el('rect', { x: x0, y: -y1, width: Math.max(1, x1 - x0), height: Math.max(1, y1 - y0), class: cl, ...o }), kop = I.find(i => i.kind === 'containment'), nw = NAST[0] * k, nh = NAST[1] * k, nx = (hala.x0 + hala.x1) / 2, ny = hala.top + 22 * k; this.W = { X0, X1, k, H: top }; this.nastX = [nx - nw / 2, nx + nw / 2, ny, ny + nh]; this.nast = el('text', { x: nx, y: -(ny + nh / 2), 'text-anchor': 'middle', 'dominant-baseline': 'central', 'font-size': 62 * k }); this.nast.textContent = tr('Nastawnia'); const gora = Math.max(top, ny + nh) + 14 * k;
    this.ja = el('path', { class: 'ja', d: 'M0 -62 L44 46 L0 22 L-44 46 Z' }); this.svg?.remove(); this.svg = el('svg', { viewBox: `${X0 - 12 * k} ${-gora} ${X1 - X0 + 24 * k} ${gora + 60 * k}`, 'aria-hidden': 'true', style: 'cursor: pointer' }, el('g', {}, rect(X0 - 12 * k, X1 + 12 * k, -46 * k, 0, 'grunt')), ...w.map(i => el('path', { class: 'mur bok', d: `M${i.x0} 0 Q${mix(i.x0, i.x1, 0.26)} ${-i.y1 * 0.62} ${mix(i.x0, i.x1, 0.2)} ${-i.y1} H${mix(i.x0, i.x1, 0.8)} Q${mix(i.x0, i.x1, 0.74)} ${-i.y1 * 0.62} ${i.x1} 0 Z` })),
      ...H.map(h => rect(h.x0, h.x1, 0, h.top, 'mur')), ...(kop ? [rect(kop.x0, kop.x1, kop.y0, kop.y1, 'mur', { rx: 60 })] : []), this._maszyny(I, {}, k), ...t.miejsca.filter(m => !m.ukryte).map(m => el('circle', { cx: m.x, cy: -(m.y + 24), r: 13 * k, fill: '#ffd23f', 'fill-opacity': 0.55 })), el('g', { class: s.tu === 'sterownia' ? 'tu' : '' }, rect(...this.nastX, 'mur')), this.nast, this.ja); this.box.append(this.svg); this.bylo = '';
  }
  /** Przenosi do miejsca najblizszego dotknietemu punktowi przekroju. */
  _klik(e) {
    const s = this.sp, q = new DOMPoint(e.clientX, e.clientY).matrixTransform(this.svg.getScreenCTM().inverse()), x = q.x, y = -q.y, n = this.nastX; this.hud.lista(false); if (x > n[0] && x < n[1] && y > n[2]) return s.skocz('sterownia', 'wejscie'); const m = s.teren.miejsca.filter(m => !m.ukryte).sort((a, b) => Math.hypot(a.x - x, a.y + 24 - y) - Math.hypot(b.x - x, b.y + 24 - y))[0]; if (m) s.skocz('teren', m.k);
  }
  /** Uproszczone maszyny w barwach rysunku: po nich widac, ktora hala jest ktora. */
  _maszyny(I, O, k) {
    const g = el('g', { class: 'maszyny' }), add = (i, c, d) => g.append(el('path', { d, fill: c })), kap = i => { const r = i.hw, y0 = -i.y0, y1 = -i.y1; return i.hh > r ? `M${i.x0} ${y1 + r} A${r} ${r} 0 0 1 ${i.x1} ${y1 + r} V${y0 - r} A${r} ${r} 0 0 1 ${i.x0} ${y0 - r} Z` : `M${i.x0 + i.hh} ${y1} H${i.x1 - i.hh} A${i.hh} ${i.hh} 0 0 1 ${i.x1 - i.hh} ${y0} H${i.x0 + i.hh} A${i.hh} ${i.hh} 0 0 1 ${i.x0 + i.hh} ${y1} Z`; }, pud = i => `M${i.x0} ${-i.y0} H${i.x1} V${-i.y1} H${i.x0} Z`;
    for (const i of I) { if (i.kind === 'vessel') add(i, '#e2703a', kap(i)); else if (i.kind === 'pool' || i.kind === 'store') add(i, '#2f7fe0', pud(i)); else if (i.kind === 'boiler') add(i, '#b06bb5', kap(i)); else if (i.kind === 'condenser') add(i, '#3f74c9', pud(i)); else if (i.kind === 'generator') add(i, '#e59a2f', pud(i)); else if (i.kind === 'turbine' || i.kind === 'low_turbine') { const [a, b] = i.flip ? [i.x1, i.x0] : [i.x0, i.x1], q = i.hh * 0.45; add(i, '#cfd6e4', `M${a} ${-i.cy - q} L${b} ${-i.y1} V${-i.y0} L${a} ${-i.cy + q} Z`); } }
    for (const i of I) if (i.kind === 'core') add(i, '#ffd9a0', pud(i)); if (O.basen && !I.some(i => i.kind === 'store')) { const [a, b, y0, y1] = O.basen, d = (b - a) * 0.2; g.append(el('path', { d: `M${a + d} ${-(y0 + (y1 - y0) * 0.24)} H${b - d} V${-(y0 + (y1 - y0) * 0.62)} H${a + d} Z`, fill: '#2f7fe0' })); } return g;
  }

  // ---- Gdzie stoi gracz ------------------------------------------------------------------------------------------
  /** Punkt na mapce i kierunek patrzenia: 0 to w strone tylu, dodatnie w lewo. */
  gdzie() {
    const s = this.sp, k = s.tu, W = this.W, p = s.p; if (this.model) { const U = s.teren.U; return k === 'teren' ? [clamp(p.x * U, W.X0, W.X1), clamp(p.y * U + 30 * W.k, 0, W.H), s.yaw] : [this.nastX[1] - 60 * W.k, (this.nastX[2] + this.nastX[3]) / 2, s.yaw]; } if (k === 'teren') { const U = s.app.plant.layout.unit, D = Math.max(...s.app.plant.c.houses.map(h => h.D), 1) / U, x = clamp(p.x * U, W.X0, W.X1); return [x, p.z >= 0 ? -mix(0.25, 0.75, clamp((p.z - D) / 40, 0, 1)) * PRZOD * W.k : W.H + LUZ * 0.4 * W.k, s.yaw]; }
    if (k === 'korytarz') return [this.naMapie(Math.abs(p.x)), mix(W.kor[1], W.kor[0], clamp((p.z + 1.7) / 3.4, 0.2, 0.8)), s.yaw]; const o = k === 'sterownia' ? this.nastX : k === 'sluza' ? [this.obszary.reaktor[0], this.obszary.reaktor[1], this.obszary.reaktor[3], W.kor[0]] : this.obszary[k], d = s.pokoj?.d; if (!o || !d) return null;
    // Sala ma wlasny uklad; na mapke obraca ja kierunek, w ktorym wchodzi sie do niej z korytarza: hale leza z przodu, nastawnia z tylu.
    const e = d.drzwi.korytarz ?? d.drzwi.sluza; if (!e) return null; const kat = (k === 'sterownia' ? Math.PI : 0) - Math.atan2(e.n[0], e.n[2]), C = Math.cos(kat), S = Math.sin(kat), obr = (x, z) => [x * C + z * S, z * C - x * S], b = d.pud ?? s.pokoj.s?.room?.BOX ?? [[-8, 0, -9], [8, 4, 1]], r = [obr(b[0][0], b[0][2]), obr(b[1][0], b[1][2])], q = obr(p.x, p.z), t = i => clamp((q[i] - Math.min(r[0][i], r[1][i])) / Math.max(1, Math.abs(r[0][i] - r[1][i])), 0.04, 0.96);
    if (k === 'sluza') return [(o[0] + o[1]) / 2, mix(o[3], o[2], t(1)), s.yaw + kat]; return [mix(o[0], o[1], t(0)), mix(o[3], o[2], mix(0.1, 0.9, t(1))), s.yaw + kat];
  }
  tick() {
    const s = this.sp; this.uloz(); if (!this.svg || !s.on) { this.box.hidden = true; return; } const mala = this.mala; if (!mala && this.box.parentNode !== this.hud.box) this.hud.box.append(this.box); if (mala && this.box.parentNode === this.hud.box) this.box.remove(); this.box.hidden = false;
    const g = this.gdzie(); this.ja.style.display = g ? '' : 'none'; if (!g) return; const t = `translate(${g[0].toFixed(0)} ${(-g[1]).toFixed(0)}) rotate(${(-g[2] * 180 / Math.PI).toFixed(0)}) scale(${this.k.toFixed(3)})`; if (t !== this.bylo) this.ja.setAttribute('transform', this.bylo = t);
  }
}
