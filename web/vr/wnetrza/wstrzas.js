// Wybuch czuc w calej elektrowni. W kazdej sali gasnie swiatlo i wraca slabsze, z sufitu sypie sie kurz i spadaja plyty, a po chwili gra mowi,
// co sie stalo, i proponuje wyjscie na zewnatrz. Na ekranie obraz przez dwie sekundy lekko drzy (nie u tych, ktorzy wylaczyli animacje);
// w goglach kamera stoi, a drza tylko przedmioty. Nic nie blyska.
import * as THREE from 'three';
import { Shader, tier } from '../tier.js';
import { FINISH } from '../look.js';
import { beat } from '../havoc.js';
import { tr } from '../words.js';
import { stan } from './wyglad.js';
import { Kleby, jasno } from './efekty.js';

const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), jest = v => Math.max(0, Math.min(1, v)), gladko = (a, b, v) => { const t = jest((v - a) / (b - a)); return t * t * (3 - 2 * t); }, TAU = 2 * Math.PI;
const spokojnie = matchMedia('(prefers-reduced-motion: reduce)');
/** Co sie wlasnie stalo z elektrownia: klucz zdarzenia -> czy trwa. */
const co = (S, k) => ({ pokrywa: k === 'rbmk' && S[19] > 0.02, wybuch: k === 'rbmk' ? S[19] > 0.02 && S[34] > 0.5 && S[55] > beat.second : S[17] > 0.5 || S[31] > 0.5, turbina: S[80] > 0.5, stop: S[10] > 0.05 });
const SILA = { pokrywa: 0.45, wybuch: 1, turbina: 0.5, stop: 0 };
/** Dawka [uSv/h] zmierzona w Czarnobylu w pierwszych godzinach: przy otwartym reaktorze, w hali turbin z odlamkami paliwa, na korytarzach, w nastawni i przy ogrodzeniu. */
const CZARNOBYL = { reaktor: 3e8, pompy: 3e8, maszynownia: 2e7, korytarz: 4e5, sterownia: 4e4, teren: 1e6 };

// ---- Plyty z sufitu ------------------------------------------------------------------------------------------------
const plyta = (() => { let g; return () => g ??= (() => { const s = new THREE.Shape([[-0.3, -0.3], [0.3, -0.3], [0.3, 0.12], [0.19, 0.17], [0.13, 0.3], [-0.3, 0.3]].map(q => new THREE.Vector2(...q))), a = new THREE.ExtrudeGeometry(s, { depth: 0.022, bevelEnabled: false }); a.rotateX(-Math.PI / 2); a.translate(0, -0.011, 0); return a; })(); })();
const farba = u => new Shader({ uniforms: u, vertexShader: 'varying vec3 vN, vQ, vW; void main() { mat4 m = modelMatrix * instanceMatrix; vN = normalize(mat3(m) * normal); vQ = position; vec4 w = m * vec4(position, 1.); vW = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }', fragmentShader: `uniform vec3 uLampy, uAwaria, uDzien, uOgienC; uniform float uSwiatlo; varying vec3 vN, vQ, vW; float h(vec2 p) { return fract(sin(dot(p, vec2(12.99, 78.23))) * 43758.5); }
void main() { vec3 n = normalize(vN); if (!gl_FrontFacing) n = -n; float z = h(floor(vQ.xz * 160.)), dziurki = step(.94, h(floor(vQ.xz * 130.) + 3.)); vec3 c = vec3(.74, .72, .67) * (.88 + .2 * z) * (1. - .4 * dziurki); c = mix(c, vec3(.42, .37, .30), step(.0105, abs(vQ.y)) < .5 ? .7 : 0.); vec3 l = (uLampy * .95 + uAwaria * .13 + uDzien * .08) * (.55 + .45 * n.y) * uSwiatlo + uOgienC * .15; gl_FragColor = vec4(c * l, 1.); ${FINISH} }`, side: THREE.DoubleSide });

/** Gruz w jednej sali: plyty, ktore spadly, plyty, ktore jeszcze wisza na jednym rogu, i kurz. `od`: chwila wybuchu na zegarze `czas`. */
class Gruz {
  constructor(sp, p, sila, juz) {
    this.p = p; const o = sp.p, box = p.d?.pud ?? p.s?.room.BOX ?? [[-8, 0, -8], [8, 4, 8]], dol = o.y < -2, H = Math.min(dol ? -0.95 : 99, (p.klucz === 'reaktor' ? 0.92 : 1) * box[1][1]) - 0.04, r = Math.random, waska = Math.min(box[1][0] - box[0][0], box[1][2] - box[0][2]), n = Math.round((tier.light ? 7 : 13) * (0.4 + 0.6 * sila)), mur = p.mury ?? [];
    this.l = []; for (let k = 0; k < 160 && this.l.length < n; k++) { const przod = r() < 0.75, a = sp.yaw + (przod ? (r() - 0.5) * 1.9 : r() * TAU), d = 1.7 + (H > 8 ? 8 : 4.6) * r(), x = o.x - Math.sin(a) * d, z = o.z - Math.cos(a) * d; if (x < box[0][0] + 0.5 || x > box[1][0] - 0.5 || z < box[0][2] + 0.5 || z > box[1][2] - 0.5) continue; if (this.l.some(q => Math.hypot(q.x - x, q.z - z) < 0.75)) continue;
      let y = sp.podloga(x, z, o.y + 0.1, p); if (y === null) continue; let zle = false; for (const m of mur) { const u = x - m.x, v = z - m.z; if (!(m.r ? Math.hypot(u, v) < m.r + 0.34 : Math.abs(u * m.c + v * m.s) < m.hx + 0.34 && Math.abs(v * m.c - u * m.s) < m.hz + 0.34)) continue; if (m.y1 > y + 1.5 || m.y0 > y + 0.3) zle = m.y1 > y + 0.1; else if (!m.r && Math.min(m.hx, m.hz) < 0.12) zle = true; else if (m.y1 > y) y = m.y1; } if (zle) continue;
      const wisi = H - y < 6 && r() < 0.25; this.l.push({ x, z, y, wisi, spin: r() * TAU, start: wisi ? 0.15 + 0.3 * r() : 0.25 + 2.4 * r() * r(), kat: (r() - 0.5) * 0.25, os: V(r() - 0.5, 0, r() - 0.5).normalize(), obr: (r() - 0.5) * 9, wych: 1.15 + 0.3 * r() }); }
    this.H = H; this.t = juz ? 99 : 0; this.u = { uLampy: stan.uLampy, uAwaria: stan.uAwaria, uDzien: stan.uDzien, uOgienC: stan.uOgienC, uSwiatlo: { value: 1 } }; this.m = new THREE.InstancedMesh(plyta(), farba(this.u), Math.max(1, this.l.length)); this.m.count = this.l.length; this.m.frustumCulled = false; this.g = new THREE.Group(); this.dziury = new THREE.InstancedMesh(plyta(), new THREE.MeshBasicMaterial({ color: 0x050505, side: THREE.DoubleSide }), Math.max(1, this.l.length)); this.dziury.count = this.l.length; this.dziury.frustumCulled = false; this.g.add(this.m, this.dziury); if (p.odbita) this.g.scale.x = -1; p.root.add(this.g); this.M = new THREE.Matrix4(); this.q = new THREE.Quaternion(); this.e = new THREE.Quaternion(); this.a = V(); this.jeden = V(1, 1, 1);
    if (!juz) { const c = stan.uCzas.value, h = H - o.y, wolno = h > 8 ? 4.5 : 1.1, l = [...this.l].sort((a, b) => a.start - b.start).slice(0, tier.light ? 4 : 7), K = (skad, w) => new Kleby(w.n, { skad, barwa: [0.86, 0.77, 0.64], raz: c, ...w }); this.kurz = l.map(q => K([q.x, H - 0.05, q.z], { n: 12, szer: 0.28, v: [0, -wolno, 0], rozrzut: 0.22, r: [0.12, h > 8 ? 1.7 : 0.75], zyje: h > 8 ? 4.6 : 3.2, start: 0.3 + q.start, alfa: 0.5 })); this.kurz.push(K([o.x - Math.sin(sp.yaw) * 3, H - 0.2, o.z - Math.cos(sp.yaw) * 3], { n: 34, szer: Math.min(5, 0.3 * waska), v: [0, -wolno * 0.55, 0], rozrzut: 0.35, r: [Math.min(0.5, 0.12 * waska), Math.min(h > 8 ? 3.4 : 1.7, 0.27 * waska)], zyje: 8, start: 2.2, alfa: 0.20 + 0.12 * sila })); for (const k of this.kurz) this.g.add(k.mesh); }
  }
  tick(dt, j) {
    const t = this.t += dt; this.u.uSwiatlo.value = this.p.u ? Math.min(1.6, 0.35 + 1.4 * this.p.u.uSred.value) : 1; if (this.kurz) { for (const k of this.kurz) k.tick(t < 13 ? 1 : 0, Math.max(j * (this.p.u ? 1.2 : 1.7), 0.07)); if (t > 13) { for (const k of this.kurz) k.dispose(); this.kurz = null; } } if (this.lezy) return; this.lezy = t > 14; const D = this.H > 8 ? 2.2 : 1;
    this.l.forEach((o, i) => { const s = Math.max(0, t - o.start), { q, e, a } = this, juz = t > o.start ? 1 : 1e-4; q.setFromAxisAngle(V(0, 1, 0), o.spin); this.dziury.setMatrixAt(i, this.M.compose(a.set(o.x, this.H + 0.026, o.z), q, this.jeden.set(D * juz, 1, D * juz)));
      if (o.wisi) { const w = o.wych * (1 - Math.exp(-s * 5) * Math.cos(s * 6)) + 0.35 * Math.exp(-s * 0.45) * Math.sin(s * 4.4) * gladko(0.2, 0.8, s); e.setFromAxisAngle(V(0, 0, 1), -w); q.multiply(e); a.set(0.3, 0, 0).applyQuaternion(q); const b = V(-0.3, 0, 0).applyQuaternion(this.e.setFromAxisAngle(V(0, 1, 0), o.spin)); a.add(b).add(V(o.x, this.H, o.z)); }
      else { const h = this.H - o.y - 0.03, T = Math.sqrt(2 * h / 8.4), k = jest(s / T), od = Math.max(0, s - T), sk = od < 0.35 ? 0.10 * Math.sin(od / 0.35 * Math.PI) : 0; e.setFromAxisAngle(o.os, k < 1 ? o.obr * k * k * 0.35 : o.kat * jest(1 - od * 2) + 0.03 * o.kat); q.premultiply(e); a.set(o.x, this.H - h * k * k + sk, o.z); }
      this.m.setMatrixAt(i, this.M.compose(a, q, this.jeden.setScalar(juz))); }); this.m.instanceMatrix.needsUpdate = this.dziury.instanceMatrix.needsUpdate = true;
  }
  dispose() { this.g.removeFromParent(); for (const m of [this.m, this.dziury]) { m.material.dispose(); m.dispose(); } for (const k of this.kurz ?? []) k.dispose(); }
}

export class Wstrzas {
  constructor(sp) { this.sp = sp; this.byly = null; this.od = {}; this.czas = 0; this.gruz = new Map(); this.kat = [0, 0, 0]; this.krok = V(); this.lampa = 1; this.drzy = 0; }
  _zapomnij() { for (const g of this.gruz.values()) g.dispose(); this.gruz.clear(); this.od = {}; this.sp.hud.wiesc(null); this.powie = null; this.lampa = 1; this.drzy = 0; this.dawka = 0; }
  _t(k) { return this.od[k] === undefined ? -1 : this.czas - this.od[k]; }
  /** Wolane co klatke, takze na terenie. `S` to stan, `kind` rodzaj reaktora. */
  tick(dt, S, kind) {
    const s = this.sp, teraz = co(S, kind), nowa = S[0] < (this.zegar ?? 0) - 0.5; this.zegar = S[0]; this.czas += dt; // Zerwana pokrywa podskakuje i opada, ale na miejsce juz nie wraca.
    if (this.byly && !nowa) for (const k of ['pokrywa', 'wybuch', 'stop']) teraz[k] ||= this.byly[k]; if (!this.byly) { this.byly = teraz; for (const k in teraz) if (teraz[k]) this.od[k] = -1e3; }
    for (const k in teraz) { if (teraz[k] && !this.byly[k]) this._zaczyna(k, kind); } if (Object.keys(teraz).some(k => !teraz[k] && this.byly[k])) this._zapomnij(); this.byly = teraz; const tw = this._t('wybuch'), tp = this._t('pokrywa'), tt = this._t('turbina');
    // Swiatlo: ile z lamp swieci. Lampy same gasna w ulamku sekundy i rozgrzewaja sie powoli (`Lampy`).
    this.lampa = tw >= 0 ? tw < 1.9 ? 0 : tw > 4.1 && tw < 4.45 && !s.vr ? 0.12 : s.tu === 'reaktor' && ['rbmk', 'bwr'].includes(kind) ? 0.16 : 0.5 : tp >= 0 ? tp < 0.6 ? 0.2 : 0.75 : tt >= 0 ? tt < 1.0 ? 0.15 : tt < 25 ? 0.8 : 1 : 1;
    // Drzenie: obraz na ekranie, przedmioty wszedzie.
    let A = 0; for (const k in this.od) { const t = this._t(k); if (t >= 0 && t < 6) A = Math.max(A, SILA[k] * gladko(0, 0.09, t) * Math.exp(-t * 1.5)); } this.drzy = A; const x = this.czas, K = s.vr || spokojnie.matches ? 0 : A * (s.tu === 'teren' ? 0.5 : 1) * gladko(0, 0.12, A); this.kat = K ? [0.010 * K * (Math.sin(x * 33) + 0.6 * Math.sin(x * 47 + 1)), 0.007 * K * (Math.sin(x * 29 + 2) + 0.6 * Math.sin(x * 53)), 0.006 * K * Math.sin(x * 38 + 4)] : [0, 0, 0]; this.krok.set(0.012 * K * Math.sin(x * 31 + 1), 0.016 * K * Math.sin(x * 41), 0);
    this._dawka(dt, S, kind, tw); this._mow(kind, S);
  }
  /** Gruz w salach, ktore teraz widac. Kto wchodzi po wybuchu, zastaje go juz na podlodze. */
  sale(dt, widac, p) {
    const w = this.od.wybuch !== undefined ? 'wybuch' : this.od.turbina !== undefined && p.klucz !== 'maszynownia' ? 'turbina' : null; if (!w) return; const t = this._t(w); if (!this.gruz.has(p) && p.klucz !== 'reaktor') { const juz = t > 3 || t < 0; this.gruz.set(p, new Gruz(this.sp, p, SILA[w], juz)); if (p.u && !juz) p.u.uMgla.value.w = Math.max(p.u.uMgla.value.w, (p.d.pud[1][1] > 8 ? 0.011 : 0.045) * SILA[w]); } for (const q of widac) { const g = this.gruz.get(q); if (g) g.tick(dt, jasno(q)); }
    for (const [q, g] of this.gruz) if (![...this.sp.sale.values()].includes(q)) { g.dispose(); this.gruz.delete(q); }
  }
  _zaczyna(k, kind) {
    this.od[k] = this.czas; this.sp.hud.wiesc(null); const s = this.sp, d = s.app.sound, blisko = s.tu === 'teren' ? 0 : 1; if (k === 'wybuch') { d.rumble?.(1.6 * blisko, 70, 0.05, 6); d.play?.('odlamki', 0.7 * blisko, 0.75, 0.5); d.play?.('jek_stali', 0.6 * blisko, 0.6, 1.6); d.play?.('odlamki', 0.4 * blisko, 1.1, 2.6); } else if (k === 'turbina' && s.tu !== 'maszynownia') { d.rumble?.(0.9 * blisko, 90, 0.05, 3); }
    if (blisko && s.vr) for (const a of s.app.xr.arms ?? []) a.buzz?.(k === 'wybuch' ? 1 : 0.5, k === 'wybuch' ? 420 : 160); this.powie = { co: k, za: k === 'wybuch' ? s.tu === 'reaktor' ? 9 : 4.6 : k === 'turbina' ? 4 : k === 'stop' ? 1 : 1e9 };
  }
  /** Co powiedziec i kiedy. W hali reaktora RBMK po chwili gracz sam wychodzi, spokojnie i ze sciemnieniem. */
  _mow(kind, S) {
    const q = this.powie, s = this.sp; if (!q) return; const t = this._t(q.co); if (!q.byla && t > q.za) {
      q.byla = true; if (s.tu === 'teren' && q.co !== 'wybuch') { this.powie = null; return; } const wyjdz = [tr('Zobacz z zewnątrz'), () => s.skocz('teren', 'brama')], zostan = s.tu === 'reaktor' && q.co === 'wybuch' ? null : [tr('Zostań tutaj'), null];
      const w = q.co === 'wybuch' ? [kind === 'rbmk' ? tr('Reaktor wybuchł') : tr('Wodór wybuchł'), kind === 'rbmk' ? tr('Moc w kilka sekund wiele razy przekroczyła znamionową, a para zerwała pokrywę ważącą dwa tysiące ton. Drugi wybuch otworzył dach i odsłonił rdzeń.') : tr('Wodór z rozgrzanych koszulek zebrał się pod dachem i wybuchł. To nie był wybuch jądrowy.'), s.tu === 'teren' ? [] : [wyjdz, zostan]] : q.co === 'turbina' ? [tr('Turbina się rozpadła'), tr('Wirnik rozpędził się za bardzo i przebił kadłub. W hali turbin płonie olej.'), s.tu === 'maszynownia' ? [] : [[tr('Pokaż halę turbin'), () => s.skocz('maszynownia', 'galeria')], zostan]] : [tr('Rdzeń się topi'), tr('Paliwo ma ponad 2500 °C i spływa na dno zbiornika. Stąd zasłania je gruby beton, ale widać je na przekroju.'), [[tr('Pokaż przekrój'), () => { s.wyjdz(); s.app.all?.(true); }], zostan]];
      if (q.co === 'turbina' && !s.plan?.maszynownia) { this.powie = null; return; } s.hud.wiesc({ tytul: w[0], tekst: w[1], guziki: w[2].filter(Boolean) });
    }
    if (q.co === 'wybuch' && s.tu === 'reaktor' && t > (kind === 'rbmk' || kind === 'bwr' ? 17 : 8) && !q.wyszedl) { q.wyszedl = true; s.skocz('teren', 'brama', false, 900).then(() => { if (this.powie === q) s.hud.wiesc(null); }); }
  }
  /** Dawkomierz: pokazuje sie, gdy jest co pokazac. Model liczy dawke w obudowie i na zewnatrz, a przy otwartym RBMK liczby sa ze zmierzonych. */
  _dawka(dt, S, kind, tw) {
    const s = this.sp, wewn = ['reaktor', 'pompy', 'sluza'].includes(s.tu); let d = Math.max(wewn ? S[85] : 0, S[86]) || 0; if (kind === 'rbmk' && this.od.wybuch !== undefined) d = Math.max(d, CZARNOBYL[s.tu] ?? 1e5); else if (kind === 'rbmk' && this.od.pokrywa !== undefined && s.tu === 'reaktor') d = Math.max(d, 4e6);
    this.dawka = this.dawka > 0 ? this.dawka * Math.exp(Math.log(Math.max(d, 0.1) / this.dawka) * (1 - Math.exp(-dt / 1.1))) : Math.max(d, 0.1); const v = this.dawka; s.hud.dawka(v > 30 ? `${tr('Promieniowanie')} ${jednostka(v)}` : '', v > 1e5 ? 2 : v > 1e3 ? 1 : 0); s.szum.licznik(dt, v > 30 ? v : 0);
  }
  dispose() { this._zapomnij(); this.byly = null; this.zegar = 0; }
}
/** Dawka na godzine w czytelnych jednostkach. */
export function jednostka(v) { if (v > 1.5e7) return tr('poza skalą, ponad 10 Sv/h'); const [k, j] = v < 1e3 ? [1, 'µSv/h'] : v < 1e6 ? [1e3, 'mSv/h'] : [1e6, 'Sv/h'], w = v / k; return `${(w < 10 ? w.toFixed(1) : String(Math.round(w))).replace('.', tr(','))} ${j}`; }
