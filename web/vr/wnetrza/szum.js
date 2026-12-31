// Dzwieki chodzenia i hal: szum turbiny idzie za obrotami, wentylacja za pradem. Wszystko liczy przegladarka, wiec nic sie nie pobiera.
import { prad } from './zywe.js';
export class Szum {
  constructor(spacer) { this.sp = spacer; this.droga = 0; }
  get zrodlo() { const s = this.sp.app.sound; return s.want && s.ctx && s.noise ? s : null; }
  _tor(nazwa, typ, f, q) { const s = this.zrodlo; if (!s) return null; if (this.dla !== s.ctx) { this.dla = s.ctx; this.tory = {}; } let t = this.tory[nazwa]; if (t) return t; const x = s.ctx, n = x.createBufferSource(), b = x.createBiquadFilter(), g = x.createGain(); n.buffer = s.noise; n.loop = true; b.type = typ; b.frequency.value = f; b.Q.value = q; g.gain.value = 0; n.connect(b).connect(g).connect(s.out); n.start(0, Math.random() * 2); return this.tory[nazwa] = { n, b, g }; }
  _ton(nazwa, f) { const s = this.zrodlo; if (!s) return null; if (this.dla !== s.ctx) { this.dla = s.ctx; this.tory = {}; } let t = this.tory[nazwa]; if (t) return t; const x = s.ctx, n = x.createOscillator(), g = x.createGain(); n.type = 'sine'; n.frequency.value = f; g.gain.value = 0; n.connect(g).connect(s.out); n.start(); return this.tory[nazwa] = { n, g }; }
  _daj(t, v) { t?.g.gain.setTargetAtTime(v, this.dla.currentTime, 0.35); }
  tick() {
    const s = this.zrodlo; if (!s) return; const S = this.sp.app.plant.S, sala = this.sp.gdzie, v = Math.min(1.1, S[5]), hala = sala === 'maszynownia' ? 1 : sala === 'korytarz' ? 0.18 : sala === 'pompy' ? 0.3 : sala === 'teren' ? 0.05 : 0.07, wiatrak = prad(S) && sala !== 'teren' ? 1 : 0;
    const a = this._tor('turbina', 'lowpass', 300, 0.4), b = this._tor('swist', 'bandpass', 1500, 5), c = this._tor('wentylacja', 'lowpass', 520, 0.2), d = this._ton('buczenie', 50), p = this._tor('pompy', 'bandpass', 240, 1.6), w = this._tor('wiatr', 'lowpass', 260, 0.1); a.b.frequency.setTargetAtTime(80 + 420 * v, this.dla.currentTime, 0.5); b.b.frequency.setTargetAtTime(300 + 1600 * v, this.dla.currentTime, 0.5); d.n.frequency.setTargetAtTime(Math.max(8, 50 * v), this.dla.currentTime, 0.4);
    this._daj(a, 0.55 * hala * v); this._daj(b, 0.05 * hala * v * v); this._daj(d, 0.035 * hala * v); this._daj(c, sala === 'sterownia' ? 0.05 * wiatrak : 0.10 * wiatrak); this._daj(p, (sala === 'pompy' ? 0.5 : sala === 'maszynownia' ? 0.12 : 0) * Math.min(1, S[15] || S[5])); this._daj(w, sala === 'teren' ? 0.12 : 0);
    // W chlodni slychac tylko wode: szum ulewy, plusk w basenie i niski lomot, razem tak glosno jak turbina w hali. Cichnie, gdy pompy przestaja ja podawac.
    if (sala === 'chlodnia' || this.tory.chlodnia) { const l = sala === 'chlodnia' ? Math.min(1, S[15]) : 0; this._daj(this._tor('chlodnia', 'highpass', 1200, 0.2), 1.15 * l); this._daj(this._tor('plusk', 'bandpass', 900, 0.4), 0.55 * l); this._daj(this._tor('lomot', 'lowpass', 420, 0.2), 0.34 * l); }
  }
  /** Syrena w dwoch tonach: glosniejsza na poczatku, potem ciszej, zeby dalo sie przy niej myslec. Para syczy tam, gdzie peka rura. */
  alarm(dt, k) {
    const s = this.zrodlo; if (!s) return; this.alarmu = k.dzwoni ? (this.alarmu ?? 0) + dt : 0; const t = this._ton('syrena', 440), g = this.sp.gdzie === 'teren' ? 0.25 : this.sp.tu === 'sterownia' ? 0.35 : 1, faza = (s.ctx.currentTime / 1.4) % 1; t.n.frequency.setTargetAtTime(faza < 0.5 ? 440 : 554, s.ctx.currentTime, 0.02); this._daj(t, k.dzwoni ? g * (this.alarmu < 12 ? 0.05 : 0.012) : 0);
    const p = this._tor('syk', 'highpass', 1800, 0.3), r = this._tor('ryk', 'bandpass', 700, 0.6), d = this._tor('drzy', 'lowpass', 110, 0.5); this._daj(p, 0.55 * (k.syczy ?? 0)); this._daj(r, 0.5 * (k.syczy ?? 0)); this._daj(d, 1.6 * (k.strach ?? 0)); const w = this._tor('deszcz', 'bandpass', 2400, 0.35); this._daj(w, 0.5 * (k.deszczu ?? 0)); const o = this._tor('plomien', 'lowpass', 420, 0.3); this._daj(o, 0.55 * (k.pozar ?? 0) * (0.8 + 0.2 * Math.sin(s.ctx.currentTime * 5.1) * Math.sin(s.ctx.currentTime * 3.3)));
  }
  cisza() { if (this.tory) for (const t of Object.values(this.tory)) { try { t.g.gain.value = 0; t.n.stop(); } catch {} } this.tory = {}; }
  _stuk(f, q, gain, ile, typ = 'bandpass', rate = 1) { const s = this.zrodlo; if (!s) return; const x = s.ctx, n = x.createBufferSource(), b = x.createBiquadFilter(), g = x.createGain(), t = x.currentTime; n.buffer = s.noise; n.playbackRate.value = rate; b.type = typ; b.frequency.value = f; b.Q.value = q; g.gain.setValueAtTime(gain, t); g.gain.exponentialRampToValueAtTime(1e-4, t + ile); n.connect(b).connect(g).connect(s.out); n.start(t, Math.random() * 2, ile + 0.02); }
  /** Licznik promieniowania: suche trzaski, tym gestsze, im wieksza dawka [uSv/h]. */
  licznik(dt, v) { if (!(v > 0) || !this.zrodlo) return; const ile = Math.min(38, 1.5 * Math.log10(v / 10) ** 2.2); if (Math.random() < ile * dt) this._stuk(3200 + 900 * Math.random(), 6, 0.35, 0.012, 'bandpass', 2); }
  /** Krok co 75 cm. */
  krok(d) { this.droga += d; if (this.droga < 0.75) return; this.droga = 0; const krata = this.sp.tu === 'teren' ? this.sp.teren.krata : this.sp.p.y > 1; this._stuk(krata ? 900 : 180 + 60 * Math.random(), krata ? 4 : 1, krata ? 0.5 : 0.8, krata ? 0.14 : 0.09); }
  drzwi() { this._stuk(300, 0.8, 0.8, 0.5); } pstryk() { this._stuk(1800, 3, 0.9, 0.03); }
}
