// Hala reaktora w chwili wybuchu, widziana od srodka. RBMK: para zrywa pokrywe, a drugi wybuch rozrywa dach i odslania plonacy szyb.
// BWR: wodor pod dachem zrywa blache i wybija panel w scianie. Swiatlo nigdy nie blyska: gasnie, a potem powoli wstaje zar.
import * as THREE from 'three';
import { Shader, tier } from '../tier.js';
import { FINISH } from '../look.js';
import { farba, F } from './forma.js';
import { B } from './czesci.js';
import { stan } from './wyglad.js';
import { Wyrwa, szum3, szykuj } from './wyrwa.js';
import { Kleby, Plomienie, Iskry, Stop, jasno, ile } from './efekty.js';
import { losy, luzem, Odlamki, blacha, sala } from './zniszczenia.js';

const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), jest = v => Math.max(0, Math.min(1, v)), mix = (a, b, t) => a + (b - a) * t, gladko = (a, b, v) => { const t = jest((v - a) / (b - a)); return t * t * (3 - 2 * t); }, TAU = 2 * Math.PI, PI = Math.PI;
const beton = farba(0x8d8a82, { tex: F.beton, rough: 0.9, brud: 0.5 }), grafit = farba(0x2b2b2d, { tex: F.odlew, rough: 0.55, brud: 0.2 }), wegiel = farba(0x1d1a18, { tex: F.beton, rough: 0.95, brud: 0.4 }), rdza = farba(0x5d5148, { tex: F.odlew, rough: 0.7, metal: 0.4, brud: 0.7 }), stal = { ...B.stal, brud: 0.5 };

/** Niebo nad dziura: noca czarne z gwiazdami, w dzien szare od dymu; od dolu rozswietla je pozar. */
function niebo(R, y) {
  const u = { uDzien: stan.uDzien, uZar: { value: 0 }, uCzas: stan.uCzas }, m = new THREE.Mesh(new THREE.SphereGeometry(R, 32, 20), new Shader({ side: THREE.BackSide, uniforms: u, vertexShader: 'varying vec3 vD; void main() { vD = normalize(position); gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }', fragmentShader: `uniform vec3 uDzien; uniform float uZar, uCzas; varying vec3 vD; float h(vec3 p) { return fract(sin(dot(p, vec3(12.99, 78.23, 37.72))) * 43758.5); }
void main() { vec3 d = normalize(vD), k = floor(d * 90.), g = fract(d * 90.) - .5; float s = step(.985, h(k)) * smoothstep(.28, .02, length(g)); vec3 c = mix(vec3(.010, .015, .030), vec3(.36, .50, .72), uDzien.g * uDzien.g) * (.6 + .6 * max(d.y, 0.)) + s * vec3(.5, .55, .65) * (1. - uDzien.g); c += vec3(.55, .20, .06) * uZar * (.35 + .65 * exp(-abs(d.y) * 2.)); gl_FragColor = vec4(c, 1.); ${FINISH} }` })); m.position.y = y; m.frustumCulled = false; m.renderOrder = -1; m.userData.u = u; return m;
}
/** Wolne miejsca na posadzce, na ktore moze cos spasc. */
const wolne = (sp, p, r, x0, x1, z0, z1, poza) => { for (let k = 0; k < 40; k++) { const X = mix(x0, x1, r()), Z = mix(z0, z1, r()); if (poza(X, Z)) continue; if (p.mury.some(m => { if (m.y0 > 1.5 || m.y1 < 0.1) return false; const u = (p.odbita ? -X : X) - m.x, v = Z - m.z; return m.r ? Math.hypot(u, v) < m.r + 0.4 : Math.abs(u * m.c + v * m.s) < m.hx + 0.4 && Math.abs(v * m.c - u * m.s) < m.hz + 0.4; })) continue; if (Math.abs(sp.podloga(p.odbita ? -X : X, Z, 0.1, p) ?? 9) > 0.03) continue; return [X, Z]; } return null; };
/** Dach rozdarty nad punktem: poszarpany owal o polosiach `a`, `b`, z blacha odgieta do gory. */
const dziuraDachu = ([x, y, z], a, b, dol) => ({ f: p => { const n = (szum3(p.x * 0.45 + 3, p.y * 0.4, p.z * 0.45) - 0.5) * 3.4 + (szum3(p.x * 1.7, p.y, p.z * 1.7) - 0.5) * 1.1; return Math.max((Math.hypot((p.x - x) / a, (p.z - z) / b) - 1) * Math.min(a, b) + n, dol - p.y); },
  gnij: (p, f) => { const k = Math.exp(-f / 0.9), g = szum3(p.x * 0.8 + 5, 1, p.z * 0.8); return p.add(V((p.x - x) * 0.05 * k, (g - 0.42) * 3.4 * k, (p.z - z) * 0.05 * k)); }, lo: [x - a - 3.4, dol, z - b - 3.4], hi: [x + a + 3.4, y + 0.3, z + b + 3.4], drobno: tier.light ? 0.62 : 0.46, pas: 2.6, grubo: 1.6, kopec: [0.25, 3] });

/** Wspolne dla obu hal: czas od wybuchu, odlamki, kurz, dym i widok nieba. */
class Hala {
  constructor(sp, p) { this.sp = sp; this.p = p; this.t = -1; }
  _rzuc(r, n, od, daj, obszar) { return Array.from({ length: n }, () => { const q = wolne(this.sp, this.p, r, ...obszar); return q && { od: od(), czas: 1.5 + 1.7 * r(), gora: 3 + 7 * r(), skala: 1, ...daj(q, r) }; }).filter(Boolean); }
  *_gruz(r, od, obszar, geo) {
    const p = this.p, lezy = (y, k = 0.2) => ([X, Z]) => ({ do: [X, y, Z], kat: new THREE.Euler((r() - 0.5) * k, r() * TAU, (r() - 0.5) * k) }), dach = farba(0xc9c3a4, { tex: F.trapez, rough: 0.6, brud: 0.7 });
    this.lataja = []; for (const zrob of [
      () => new Odlamki(p, geo(f => blacha(f, 2.4, 1.5, 3.4, dach, 5, 0.22)), this._rzuc(r, 9, od, q => ({ ...lezy(0.12, 0.3)(q), skala: 0.6 + 0.6 * r(), czas: 2 + 1.6 * r() }), obszar)),
      () => new Odlamki(p, geo(f => { const s = losy(9); f.box([-0.3, -0.16, -0.24], [0.3, 0.16, 0.24], beton, { faza: 0.05 }); f.box([-0.12, 0.1, -0.1], [0.22, 0.24, 0.16], beton, { faza: 0.04 }); for (let i = 0; i < 4; i++) f.walec([0.26, -0.1 + i * 0.06, -0.15 + i * 0.09], [0.52 + 0.2 * s(), -0.16 + i * 0.12, -0.2 + 0.4 * s()], 0.008, rdza, { n: 5 }); }), this._rzuc(r, 26, od, q => ({ ...lezy(0.13, 0.5)(q), skala: 0.35 + 1.1 * r() ** 2 }), obszar)),
      () => new Odlamki(p, geo(f => f.box([-0.06, -0.04, -0.05], [0.06, 0.04, 0.05], beton, { faza: 0.012 })), this._rzuc(r, 90, od, q => ({ ...lezy(0.03, 1)(q), skala: 0.4 + 1.4 * r() }), obszar)),
      () => new Odlamki(p, geo(f => { f.dwuteownik([-1.6, 0, 0], [1.5, 0.12, 0], 0.24, 0.14, rdza, { t: 0.014 }); f.belka([-0.4, 0.05, 0], [0.5, 0.7, 0.3], 0.07, 0.07, rdza); }), this._rzuc(r, 7, od, q => ({ ...lezy(0.14, 0.2)(q), skala: 0.6 + 0.6 * r(), czas: 2.2 + r() }), obszar)),
    ]) { yield; this.lataja.push(zrob()); }
  }
  /** Dziury, a potem gruz i dym. Po kawalku, jeszcze zanim cokolwiek wybuchnie, zeby w najwazniejszej chwili obraz nie stanal. */
  *_praca() { this.wyrwy = []; for (const o of this._dziury()) { const w = new Wyrwa(this.p, o, false); this.wyrwy.push(w); while (!w.krok(0)) yield; } yield* this._buduj(); }
  _otworz(v) { if (v && this.sp.tu === this.p.klucz) for (const o of this.lataja) o.omin(this.p.tam(this.sp.p)); if (this.g) this.g.visible = v; for (const w of this.wyrwy ?? []) v ? w.pokaz() : w.cofnij(); }
  dispose() { for (const w of this.wyrwy ?? []) w.dispose(); this.wyrwy = null; }
}

/** RBMK. Czas `t` liczy sie od drugiego wybuchu, `pokrywa` od pierwszego. */
class HalaRbmk extends Hala {
  _dziury() { return [dziuraDachu([-0.5, 24, 0], 8.6, 7.6, 20.1), { f: q => Math.min(Math.max(Math.hypot(q.x, q.z) - 7.44, Math.abs(q.y) - 0.3), Math.max(Math.abs(q.x - 3) - 3.5, 0.03 - q.y, q.y - 19, Math.abs(q.z) - 11.42)), lo: [-7.6, -0.4, -11.5], hi: [7.6, 19.1, 11.5], drobno: 1.6, pas: 0.05, spod: null }]; }
  *_buduj() {
    const { p } = this, r = losy(1986), g = this.g = new THREE.Group(), geo = b => { const m = luzem(p, b); return m.geometry; }, R = 7.44; g.visible = false; p.root.add(g);
    // Szyb: osmalone sciany i konce porozrywanych kanalow.
    g.add(luzem(p, f => { f.obrot([[R, -11], [R, 0.0]], wegiel, { n: 72, na: -1 }); f.obrot([[R + 0.02, 0.002], [R + 0.9, 0.006]], wegiel, { n: 72, na: -1 }); for (let i = 0; i < 90; i++) { const a = TAU * r(), d = R - 0.15 - 1.5 * r(), y = -9 + 6.5 * r(), l = 1 + 2.6 * r(), x = d * Math.cos(a), z = d * Math.sin(a); f.rura([[x, -11, z], [x, y, z], [x + (r() - 0.5) * 1.6, y + l * 0.6, z + (r() - 0.5) * 1.6], [x + (r() - 0.5) * 2.2, y + l * (0.3 + 0.7 * r()), z + (r() - 0.5) * 2.2]], 0.05, rdza, { luk: 0.3, n: 7 }); } }));
    yield;
    // Pokrywa o srednicy siedemnastu metrow stoi w szybie prawie pionowo, tak jak zostala naprawde. Z obu stron stercza kikuty kanalow.
    const elena = this.elena = luzem(p, f => { f.obrot([[0, -1.1], [6.7, -1.1], [6.75, -1.0], [6.75, 1.0], [6.7, 1.1], [0, 1.1]], rdza, { n: 64 }); f.obrot([[6.75, -0.35], [6.95, -0.35], [6.95, 0.35], [6.75, 0.35]], stal, { n: 64 }); for (let i = -12; i <= 12; i++) for (let j = -12; j <= 12; j++) { const x = i * 0.5 + (j & 1) * 0.25, z = j * 0.46; if (Math.hypot(x, z) > 6.3 || r() < 0.18) continue; for (const s of [-1, 1]) { const l = 0.15 + (r() < 0.25 ? 1.7 : 0.6) * r(), u = (r() - 0.5) * l * 0.8, v = (r() - 0.5) * l * 0.8; f.walec([x, s * 1.08, z], [x + u, s * (1.1 + l), z + v], 0.055, s > 0 && r() < 0.3 ? stal : rdza, { n: 7, kon: [1] }); } } }); elena.position.set(-1.6, -0.9, 0.4); elena.rotation.set(0.12, 0.3, 1.28); g.add(elena);
    yield;
    // Maszyna zaladowcza zlozyla sie na szyb.
    const m1 = farba(0x8d9494, { tex: F.gladki, rough: 0.45, brud: 0.8 }), m2 = farba(0x3f6076, { tex: F.gladki, rough: 0.5, brud: 0.8 }), wrak = luzem(p, f => { f.obrot([[0, -0.4], [0.34, -0.35], [0.34, 0], [0.95, 0], [1.12, 0.15], [1.12, 2.2], [0.92, 2.5], [0.92, 9.2], [1.2, 9.3], [1.2, 12], [0.86, 12.3], [0.86, 14.6], [0, 14.6]], m1, { n: 36 }); for (const h of [0.2, 2.1, 5, 7.2]) f.obrot([[0.9, h - 0.03], [h < 4 ? 1.24 : 1.06, h - 0.03], [h < 4 ? 1.24 : 1.06, h + 0.03], [0.9, h + 0.03]], stal, { n: 32 }); }); wrak.position.set(4.6, -3.6, -3.4); wrak.rotation.set(-0.42, 0.2, -0.86); g.add(wrak);
    g.add(luzem(p, f => { for (const [a, b] of [[[1.6, 10.4, -11.2], [0.6, 0.7, 5.6]], [[4.8, 11.1, 11.0], [6.4, -1.0, -1.8]], [[4.9, 10.8, -11.1], [7.6, 0.8, -6.4]]]) f.dwuteownik(a, b, 1.5, 0.6, m2, { t: 0.05 }); for (let i = 0; i < 5; i++) f.rura([[-3 + i * 1.9, 21.4, -5 + i], [-3.2 + i * 2, 17 - i, -4.6 + i], [-2.5 + i * 2.1, 14.5 - i * 1.2, -4 + i * 1.1]], 0.03, B.guma, { luk: 0.8, n: 6 }); }));
    yield;
    // Grafit z rdzenia, klocki plyty i kawalki kanalow leza w calej hali.
    const obszar = [-16.2, 28, -11, 11, (x, z) => Math.hypot(x, z) < 8.2 || x > 14 && x < 25 && z > -10 && z < -3], od = () => [(r() - 0.5) * 8, -0.5 + r() * 2, (r() - 0.5) * 8]; yield* this._gruz(r, od, obszar, geo); const w = (y, k) => ([X, Z]) => ({ do: [X, y, Z], kat: new THREE.Euler((r() - 0.5) * k, r() * TAU, (r() < 0.3 ? PI / 2 : 0) + (r() - 0.5) * k) });
    this.lataja.push(new Odlamki(p, geo(f => { f.box([-0.3, -0.125, -0.125], [0.3, 0.125, 0.125], grafit, { faza: 0.012 }); f.kolo([0.301, 0, 0], [1, 0, 0], 0.057, B.czarny, { n: 16 }); f.kolo([-0.301, 0, 0], [-1, 0, 0], 0.057, B.czarny, { n: 16 }); }), this._rzuc(r, 64, od, q => ({ ...w(0.125, 0.16)(q), skala: 0.55 + 0.5 * r() }), obszar)));
    for (const [n, c] of [[26, 0x868b8c], [9, 0xa93226], [9, 0x3c8a55], [5, 0xd0a52a]]) { const m = farba(c, { tex: F.gladki, rough: 0.5, metal: 0.4, brud: 0.7 }); this.lataja.push(new Odlamki(p, geo(f => { f.box([-0.12, -0.12, -0.12], [0.12, 0.12, 0.12], m, { faza: 0.012 }); f.walec([0, -0.62, 0], [0, -0.12, 0], 0.05, rdza, { n: 9 }); }), this._rzuc(r, n, od, ([X, Z]) => ({ do: [X, 0.12, Z], kat: new THREE.Euler(PI / 2 + (r() - 0.5) * 0.2, 0, r() * TAU) }), obszar))); }
    for (const o of this.lataja) g.add(o.mesh);
    yield;
    // Zar na dnie szybu, ogien wokol pokrywy, dym, para i iskry.
    this.zar = new Stop(7.4); this.zar.mesh.position.y = -8.4; const og = []; for (let i = 0; i < 15; i++) { const a = TAU * i / 15 + r() * 0.3, d = 3.6 + 3 * r(); og.push([d * Math.cos(a), -4.2 + 2.4 * r(), d * Math.sin(a), 1.3 + 0.8 * r(), 3.2 + 2.8 * r()]); } for (const [x, z] of [[-10.5, -6.5], [11.5, 6.2], [-9.4, 8.2]]) og.push([x, 0, z, 0.6, 1.1], [x + 0.5, 0, z + 0.3, 0.5, 0.8]); this.ogien = new Plomienie(og);
    this.dym = new Kleby(46, { skad: [0, -2, 0], szer: 5.2, v: [0.3, 5.2, 0], rozrzut: 1.1, r: [1.3, 6.2], zyje: 7.5, barwa: [0.13, 0.12, 0.11], zar: [0.9, 0.30, 0.06], alfa: 0.55 }); this.para = new Kleby(80, { skad: [0, 0.2, 0], szer: 6.6, v: [0, 15, 0], rozrzut: 2.6, r: [0.8, 4.2], zyje: 2.6, opor: 0.7, sufit: 22.6, barwa: [0.86, 0.88, 0.90], alfa: 0.5 }); this.wybuch = new Kleby(110, { skad: [0, 1.5, 0], szer: 5.5, v: [0, 7, 0], rozrzut: 15, r: [1.6, 6.5], zyje: 7, opor: 1.5, barwa: [0.36, 0.33, 0.30], zar: [1.0, 0.36, 0.08], alfa: 0.75, raz: -100, start: 0.35 }); this.iskry = new Iskry(420, { skad: [0, 0.5, 0], v: [0, 15, 0], rozrzut: 11, zyje: 3.2, raz: -100, start: 1.6 }); this.skry = new Iskry(120, { skad: [0, -1, 0], v: [0, 9, 0], rozrzut: 4, zyje: 3 });
    for (const k of [this.dym, this.wybuch]) k.tarcza(elena, 6.8, 1.15); this.niebo = niebo(70, 0); g.add(this.zar.mesh, this.ogien.mesh, this.dym.mesh, this.para.mesh, this.wybuch.mesh, this.iskry.mesh, this.skry.mesh, this.niebo);
  }
  /** Kto stal na plycie, budzi sie obok szybu: obraz na chwile ciemnieje, kamera sie nie rusza. */
  _odsun() {
    const s = this.sp, a = Math.atan2(s.p.z, s.p.x); if (Math.hypot(s.p.x, s.p.z) > 9.4) return; for (const d of [0, 0.5, -0.5, 1, -1, 1.6, -1.6, 2.4, 3.1]) { const q = V(10.4 * Math.cos(a + d), 0, 10.4 * Math.sin(a + d)); if (Math.abs(q.z) > 10.6) continue; const byl = q.clone(); s._pchnij(q); if (q.distanceTo(byl) > 0.3 || s.podloga(q.x, q.z, 0.1) === null) continue; s.mrok(1).then(() => { s._stoi(q, Math.atan2(q.x, q.z)); s.v.set(0, 0, 0); s.idzie = null; setTimeout(() => s.mrok(0), 500); }); return; }
  }
  tick(dt, S, tu) {
    const { p } = this, { pokrywa: lid, wybuch: ruin } = this.sp.wstrzas.byly; this.swieci = 0; if (tu && S[1] > 1.35 || lid) szykuj(this, lid ? 1e9 : this.sp.vr ? 3 : 6);
    if (!lid) { if (this.pokrywa >= 0) { this.pokrywa = this.t = -1; this._otworz(false); if (this.mur) p.mury.splice(p.mury.indexOf(this.mur), 1); this.mur = null; p.u.uDym.value.y = 0; p.u.uMgla.value.w = 0; } return; }
    if (!(this.pokrywa >= 0)) { this.pokrywa = 0; this.g.visible = true; for (const o of this.g.children) o.visible = o === this.para.mesh; } this.pokrywa += dt; const k = this.pokrywa, j = Math.max(jasno(p), 0.1);
    if (ruin && this.t < 0) { this.t = 0; for (const o of this.g.children) o.visible = true; this._otworz(true); const c = stan.uCzas.value; this.wybuch.ustaw({ raz: c }); this.iskry.ustaw({ raz: c }); for (const o of this.lataja) o.lezy = false; p.mury.push(this.mur = { x: 0, z: 0, r: 7.95, y0: -1, y1: 3 }); if (tu) this._odsun(); } else if (this.t >= 0) this.t += dt;
    const t = this.t, po = t >= 0; this.para.tick(po ? Math.exp(-t / 2.5) : gladko(0, 0.25, k), j, this.sp.vr ? 0.5 : 1); this.gdzie = po ? [0, 2.2, 0] : [0, -0.4, 0]; this.zasieg = 38; this.swieci = po ? 0.55 + 1.75 * gladko(0.15, 1.6, t) - 0.7 * gladko(3, 9, t) : 0.55 * gladko(0.1, 1.2, k); const m = p.u.uMgla.value, d = p.u.uDym.value;
    if (!po) { m.w = Math.max(m.w, 0.05 * gladko(0, 1.5, k)); return; } for (const o of this.lataja) o.tick(t); const ile = this.sp.vr ? 0.45 : 1; this.wybuch.tick(t < 9 ? 1 : 0, Math.max(j, 0.35), ile); /* W goglach dym rysuje sie dwa razy i kosztuje najwiecej. */ this.iskry.tick(t < 6 ? 1 : 0); this.skry.tick(gladko(2, 5, t)); this.ogien.tick(gladko(0.3, 2.4, t)); this.dym.tick(gladko(0.6, 4, t), 0.75, this.sp.vr ? 0.7 : 1); this.zar.tick(1, 1); this.niebo.userData.u.uZar.value = gladko(0.3, 3, t); m.w = 0.016 + 0.10 * Math.exp(-t / 2.6); d.x = 13; d.y = 0.05 * gladko(2, 10, t);
  }
}

/** BWR: wodor zebral sie pod dachem najwyzszej hali i zerwal go razem z panelem w scianie. */
class HalaBwr extends Hala {
  _dziury() { return [dziuraDachu([-2, 18, -0.5], 13.5, 8.2, 14.6), { f: q => Math.max(20.4 - q.x, Math.abs(q.y - 7.6) - 3.1 + (szum3(q.y * 1.3, q.z * 1.3, 2) - 0.5) * 1.8, Math.abs(q.z + 1) - 3.8 + (szum3(q.y * 1.1, q.z * 1.1, 7) - 0.5) * 1.8), gnij: (q, f) => q.add(V(1.1 * Math.exp(-f / 0.5) * szum3(q.y * 2, q.z * 2, 4), 0, 0)), lo: [20.3, 3, -7], hi: [21.3, 13, 5], drobno: 0.2, pas: 1.4, grubo: 2, kopec: [0.45, 1.6] }]; }
  *_buduj() {
    const { p } = this, r = losy(2011), g = this.g = new THREE.Group(), geo = b => luzem(p, b).geometry, od = () => [(r() - 0.5) * 24, 14 + 3 * r(), (r() - 0.5) * 14]; g.visible = false; p.root.add(g); yield* this._gruz(r, od, [-20, 20, -12, 11, (x, z) => Math.hypot(x + 2.5, z) < 1 || x > 4.6 && x < 17.4 && z > -6.2 && z < 4.4 || x > -19.8 && x < -9.8 && Math.abs(z) < 4.8], geo); for (const o of this.lataja) { for (const q of o.l) { q.gora = 0.4 * r(); q.czas = 1.4 + r(); } g.add(o.mesh); }
    g.add(luzem(p, f => { for (let i = 0; i < 6; i++) f.rura([[-9 + i * 2.8, 17.6, -4 + i * 1.4], [-9.2 + i * 2.9, 14 - i * 0.4, -3.6 + i * 1.3], [-8.4 + i * 2.8, 12 - i * 0.7, -3 + i * 1.2]], 0.03, B.guma, { luk: 0.8, n: 6 }); }));
    this.pyl = new Kleby(120, { skad: [-1, 13, -0.5], szer: 12, v: [0, -2.4, 0], rozrzut: 9, r: [1.2, 5.5], zyje: 8, opor: 1.2, barwa: [0.62, 0.60, 0.56], zar: [0.5, 0.24, 0.10], alfa: 0.62, raz: -100, start: 0.5 }); this.iskry = new Iskry(160, { skad: [-1, 14, 0], v: [0, 1, 0], rozrzut: 9, zyje: 2.4, raz: -100, start: 0.8 }); this.dym = new Kleby(26, { skad: [-2.5, 0.2, 0], szer: 4.5, v: [0, 2.6, 0], rozrzut: 0.6, r: [0.8, 4], zyje: 8, barwa: [0.75, 0.76, 0.78], alfa: 0.35 }); this.niebo = niebo(70, 0); g.add(this.pyl.mesh, this.iskry.mesh, this.dym.mesh, this.niebo);
  }
  tick(dt, S, tu) {
    const { p } = this, wyb = S[17] > 0.5; this.swieci = 0; if (tu && S[23] + S[36] > 0 || wyb) szykuj(this, wyb ? 1e9 : this.sp.vr ? 3 : 6); if (!wyb) { if (this.t >= 0) { this.t = -1; this._otworz(false); p.u.uMgla.value.w = 0; } return; }
    if (this.t < 0) { this.t = 0; this._otworz(true); const c = stan.uCzas.value; this.pyl.ustaw({ raz: c }); this.iskry.ustaw({ raz: c }); for (const o of this.lataja) o.lezy = false; } else this.t += dt; const t = this.t, j = Math.max(jasno(p), 0.18 + 0.5 * stan.uDzien.value.g); for (const o of this.lataja) o.tick(t); this.pyl.tick(t < 11 ? 1 : 0, j, this.sp.vr ? 0.5 : 1); this.iskry.tick(t < 5 ? 1 : 0); this.dym.tick(gladko(2, 7, t), j); p.u.uMgla.value.w = 0.008 + 0.09 * Math.exp(-t / 3); this.gdzie = [-1, 14, 0]; this.zasieg = 34; const ogien = 1.1 * gladko(0.05, 0.5, t) * (1 - gladko(0.7, 2.6, t)), d = stan.uDzien.value, niebo = 0.75 * d.g * gladko(1.2, 4, t); // Przez dziure w dachu wpada swiatlo dnia.
    this.swieci = ogien + niebo; const w = ogien / Math.max(this.swieci, 1e-3); this.barwa = [mix(0.85, 1.25, w), mix(0.98, 0.52, w), mix(1.15, 0.16, w)];
  }
}
sala(/^rbmk$/, HalaRbmk); sala(/^bwr$/, HalaBwr);
