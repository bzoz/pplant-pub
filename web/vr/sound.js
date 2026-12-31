// Dzwieki awarii: wlasne, z assets/dzwieki, a pomruk i ogien liczy przegladarka. Nic nie gra, dopoki gracz czegos nie nacisnie.
const NAMES = ['wybuch', 'odlamki', 'pekniecie', 'jek_stali', 'para', 'alarm'];

export class Sound {
  /** `names` to probki do pobrania; w grze gra je ona sama. */
  constructor(names = NAMES) {
    this.names = names; this.want = true; this.list = {}; this.loops = {};
    try { this.want = localStorage.getItem('elektrownia-dzwiek') !== 'nie'; } catch {}
    const wake = () => { if (this.still) return; if (this.ctx) { this.ctx.resume?.(); return; } if (this.want) this._start(); }; for (const k of ['pointerup', 'keydown']) addEventListener(k, wake);
  }
  set(v) { this.want = v; try { localStorage.setItem('elektrownia-dzwiek', v ? 'tak' : 'nie'); } catch {} if (v) this._start(); if (this.out) this.out.gain.setTargetAtTime(v ? 0.55 : 0, this.ctx.currentTime, 0.05); }
  _start() {
    if (this.ctx) return; const A = window.AudioContext ?? window.webkitAudioContext; if (!A) return;
    const x = this.ctx = new A(), press = x.createDynamicsCompressor(); this.out = x.createGain(); this.out.gain.value = 0.55; this.out.connect(press).connect(x.destination);
    const n = x.sampleRate * 3, b = this.noise = x.createBuffer(1, n, x.sampleRate), d = b.getChannelData(0); let v = 0; for (let i = 0; i < n; i++) { v = v * 0.985 + (Math.random() * 2 - 1) * 0.12; d[i] = v; }
    for (const k of this.names) fetch(new URL(`./dzwieki/${k}.ogg`, import.meta.url)).then(r => r.arrayBuffer()).then(q => x.decodeAudioData(q)).then(q => { this.list[k] = q; }).catch(() => {});
  }
  /** Gdy nikt nie patrzy, karta dzwiekowa tez odpoczywa. */
  sleep(v) { this.still = v; clearTimeout(this.off); if (v) this.off = setTimeout(() => this.ctx?.suspend(), 600); else this.ctx?.resume(); }
  /** Jeden dzwiek: glosnosc, predkosc (nizsza to wiekszy i ciezszy) i opoznienie w sekundach. */
  play(name, gain = 1, rate = 1, late = 0) {
    const b = this.list[name], x = this.ctx; if (!b || !this.want) return; const s = x.createBufferSource(), g = x.createGain(); s.buffer = b; s.playbackRate.value = rate; g.gain.value = gain; s.connect(g).connect(this.out); s.start(x.currentTime + late);
  }
  /** Niski pomruk: narasta przez `rise` i gasnie przez `fall` sekund. */
  rumble(gain, tone, rise, fall, late = 0) {
    const x = this.ctx; if (!x || !this.want || !(gain > 1e-4)) return; /* Narastania do zera przegladarka nie przyjmuje i rzuca blad. */ const s = x.createBufferSource(), f = x.createBiquadFilter(), g = x.createGain(), t = x.currentTime + late;
    s.buffer = this.noise; s.loop = true; f.type = 'lowpass'; f.frequency.value = tone; g.gain.setValueAtTime(1e-4, t); g.gain.exponentialRampToValueAtTime(gain, t + rise); g.gain.exponentialRampToValueAtTime(1e-4, t + rise + fall); s.connect(f).connect(g).connect(this.out); s.start(t); s.stop(t + rise + fall + 0.05);
  }
  /** Dzwiek ciagly o glosnosci `gain`; zero go wylacza. */
  hold(name, gain, rate = 1) {
    const x = this.ctx, b = name === 'ogien' || name === 'deszcz' ? this.noise : this.list[name]; let l = this.loops[name]; if (!x || !b) return; if (!l) { if (!(gain > 0)) return; const s = x.createBufferSource(), g = x.createGain(), f = x.createBiquadFilter(); s.buffer = b; s.loop = true; s.playbackRate.value = rate; f.type = name === 'deszcz' ? 'highpass' : 'lowpass'; f.frequency.value = name === 'ogien' ? 420 : name === 'deszcz' ? 1500 : 9000; g.gain.value = 0; s.connect(f).connect(g).connect(this.out); s.start(); l = this.loops[name] = { s, g }; }
    l.g.gain.setTargetAtTime(gain, x.currentTime, 0.4); if (!(gain > 0) && !l.end) { l.end = true; l.s.stop(x.currentTime + 2); delete this.loops[name]; }
  }
}
