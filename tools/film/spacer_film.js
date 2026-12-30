async (o) => {
  const { trasa } = await import('/vr/wnetrza/trasa.js'), a = diorama.app, w = a.walk, r = a.renderer, FPS = o.fps, dt = 1 / FPS, PI = Math.PI;
  r.setAnimationLoop(null); await new Promise(q => setTimeout(q, 200)); r.setPixelRatio(o.ostrosc); r.setSize(o.w, o.h, false); a._suit = () => {};
  await Promise.all([600, 500].map(k => document.fonts.load(`${k} 40px Barlow`, 'ąŻ1')));
  const raport = [], cv = new OffscreenCanvas(o.w, o.h), g = cv.getContext('2d', { alpha: false }); g.imageSmoothingQuality = 'high';
  // Dzwiek gry liczony razem z klatkami.
  let off = null, gotowy = null, nast = null;
  if (o.dzwiek) { off = new OfflineAudioContext(2, 48000 * o.max, 48000); const s = a.sound; s.ctx = null; s.loops = {}; s.want = true; const A = window.AudioContext; window.AudioContext = function () { return off; }; s._start(); window.AudioContext = A; await new Promise(q => setTimeout(q, 700)); nast = off.suspend(0); gotowy = off.startRendering(); await nast; }
  // Obraz
  let enc = null, porcje = [], blad = null; if (o.film) { enc = new VideoEncoder({ output: c => { const b = new Uint8Array(c.byteLength); c.copyTo(b); porcje.push(b); }, error: e => { blad = e; } }); enc.configure({ codec: 'avc1.64002A', width: o.w, height: o.h, framerate: FPS, bitrate: 40e6, avc: { format: 'annexb' }, latencyMode: 'quality', hardwareAcceleration: 'prefer-software' }); }
  const wyslij = async () => { if (!porcje.length) return; const l = porcje; porcje = []; await fetch('/film', { method: 'POST', body: new Blob(l) }); };
  // Chod
  let droga = [], tempo = 1.7, cel = null, vy = 0, vp = 0, faza = 0, n = 0, czern = 1, chceCzern = 0, napis = null, stoiOd = 0, bob = 0;
  const kat = x => Math.atan2(Math.sin(x), Math.cos(x));
  w._pochyl = function (d) { const z = w.p.clone().set(0, 0, 0); if (w.nad) { z.copy(w.nad).sub(w.p); z.y -= 1.68; const L = z.length(); z.multiplyScalar(Math.max(0, Math.min(0.55, L - 0.8)) / L); } w._nach ??= z.clone().set(0, 0, 0); w._nach.lerp(z, 1 - Math.exp(-d * 2.2)); w.pochyl.copy(w._nach); w.pochyl.y += bob * Math.sin(faza * 2) * 0.014; w.pochyl.x += bob * Math.cos(w.yaw) * Math.sin(faza) * 0.01; w.pochyl.z -= bob * Math.sin(w.yaw) * Math.sin(faza) * 0.01; };
  w._ruch = function (d) {
    while (droga.length > 1 && Math.hypot(droga[0][0] - w.p.x, droga[0][1] - w.p.z) < 0.45) droga.shift();
    const z = w.p.clone().set(0, 0, 0); let ile = 0; if (droga.length) { const dx = droga[0][0] - w.p.x, dz = droga[0][1] - w.p.z, L = Math.hypot(dx, dz); let R = L; for (let i = 1; i < droga.length; i++) R += Math.hypot(droga[i][0] - droga[i - 1][0], droga[i][1] - droga[i - 1][1]); if (R < 0.1) droga = []; else { ile = Math.min(1, R * 1.1 + 0.08); z.set(dx, 0, dz).multiplyScalar(tempo * ile / L); } }
    w.v.lerp(z, 1 - Math.exp(-d * 4)); if (w.v.lengthSq() > 1e-4) { const s = w.przesun(w.v.x * d, w.v.z * d); w.szum.krok(s); faza += s * PI / 0.75; stoiOd = s < w.v.length() * d * 0.2 ? stoiOd + d : 0; } bob += ((w.v.length() > 0.4 ? 1 : 0) - bob) * (1 - Math.exp(-d * 4));
    let y = w.yaw, p = 0; if (cel?.kat) [y, p] = cel.kat; else if (cel?.p) { const q = cel.p, dx = q[0] - w.p.x, dz = q[2] - w.p.z; y = Math.atan2(-dx, -dz); p = Math.atan2(q[1] - w.p.y - 1.68, Math.hypot(dx, dz)); } else if (droga.length) { let q = droga[0], L = Math.hypot(q[0] - w.p.x, q[1] - w.p.z); if (L < 1.6 && droga[1]) { const t = 1 - L / 1.6; q = [q[0] + (droga[1][0] - q[0]) * t * 0.5, q[1] + (droga[1][1] - q[1]) * t * 0.5]; } if (Math.hypot(q[0] - w.p.x, q[1] - w.p.z) > 0.5) y = Math.atan2(w.p.x - q[0], w.p.z - q[1]); p = cel?.pitch ?? -0.03; }
    const O = 2.6, e = kat(y - w.yaw), f = p - w.pitch; vy += (O * O * e - 2 * O * vy) * d; vp += (O * O * f - 2 * O * vp) * d; vy = Math.max(-1.5, Math.min(1.5, vy)); w.yaw += vy * d; w.pitch += vp * d;
    const h = w.podloga(w.p.x, w.p.z, w.p.y + 0.05); if (h !== null) w.p.y += (h - w.p.y) * (1 - Math.exp(-d * 9)); if (w.tu !== 'teren') w._przejdz();
  };
  const klatka = async () => {
    r.info.reset(); w.tick(dt); czern += Math.sign(chceCzern - czern) * Math.min(Math.abs(chceCzern - czern), dt / 0.45);
    const zdj = o.co && n % Math.round(o.co * FPS) === 0; if (enc || zdj) {
      g.globalAlpha = 1; g.drawImage(r.domElement, 0, 0, o.w, o.h); if (czern > 0) { g.globalAlpha = czern; g.fillStyle = '#000'; g.fillRect(0, 0, o.w, o.h); }
      if (napis) { const t = (n - napis.od) / FPS, al = Math.min(1, t / 0.5, (4.6 - t) / 0.6), k = o.h / 1080; if (al > 0) { g.globalAlpha = al; const gr = g.createLinearGradient(0, o.h - 260 * k, 0, o.h); gr.addColorStop(0, 'rgba(6,10,18,0)'); gr.addColorStop(1, 'rgba(6,10,18,.72)'); g.fillStyle = gr; g.fillRect(0, o.h - 260 * k, o.w, 260 * k); g.fillStyle = '#fff'; g.font = `600 ${54 * k}px Barlow`; g.fillText(napis.a, 80 * k, o.h - 112 * k); g.font = `500 ${31 * k}px Barlow`; g.fillStyle = '#d5dde8'; g.fillText(napis.b, 80 * k, o.h - 62 * k); } }
      g.globalAlpha = 1; if (enc) { if (blad) throw blad; const f = new VideoFrame(cv, { timestamp: Math.round(n * 1e6 / FPS), duration: Math.round(1e6 / FPS) }); enc.encode(f, { keyFrame: n % (FPS * 2) === 0 }); f.close(); while (enc.encodeQueueSize > 6) await new Promise(q => setTimeout(q, 1)); if (n % 120 === 0) await wyslij(); }
      if (zdj) await fetch(`/zdj/${String(Math.round(n / FPS * 10)).padStart(5, '0')}-${w.tu}`, { method: 'POST', body: await cv.convertToBlob({ type: 'image/jpeg', quality: 0.8 }) }); }
    n++; if (!enc && n % 30 === 0) await new Promise(q => setTimeout(q, 0)); if (off) { nast = off.suspend(n / FPS); off.resume(); await nast; } if (n / FPS > o.max - 2) throw new Error('za dlugo');
  };
  const s0 = () => (n / FPS).toFixed(1);
  const czekaj = async (s, c = cel) => { cel = c; for (let i = 0; i < s * FPS; i++) await klatka(); };
  /** Idzie do punktu; `prosto` bez szukania drogi. `az` konczy wczesniej. */
  const idz = async (x, z, { c = null, v = 1.7, prosto = false, az = 0.25, dalej = false } = {}) => { cel = c; tempo = v; if (prosto) droga = [...(dalej ? droga : []), [x, z]]; else { const y = w.p.y, l = trasa(w.tu === 'teren' ? w.teren.mury : w.pokoj.mury, [w.p.x, w.p.z], [x, z], y, (q, t) => w.podloga(q, t, y) !== null); if (!l) raport.push(`${s0()} BRAK DROGI ${w.tu} ${x},${z}`); droga = l ?? [[x, z]]; } const od = n; stoiOd = 0; while (droga.length && Math.hypot(x - w.p.x, z - w.p.z) > az && stoiOd < 1.5 && n - od < 45 * FPS) await klatka(); if (Math.hypot(x - w.p.x, z - w.p.z) > az + 0.2) raport.push(`${s0()} NIE DOSZEDL ${w.tu} ${x},${z}: ${w.p.x.toFixed(1)},${w.p.y.toFixed(1)},${w.p.z.toFixed(1)}`); };
  const drzwi = async (k, v = 1.6) => { const d = w.pokoj.d.drzwi[k], skad = w.tu; await idz(d.pos[0] + d.n[0] * 1.5, d.pos[2] + d.n[2] * 1.5, { v, az: 0.35 }); cel = null; droga = [[d.pos[0] - d.n[0] * 1.2, d.pos[2] - d.n[2] * 1.2]]; tempo = v; const od = n; while (w.tu === skad && n - od < 9 * FPS) await klatka(); if (w.tu === skad) raport.push(`${s0()} NIE PRZESZEDL ${skad}->${k}`); const e = w.pokoj.d.drzwi[skad]; droga = [[e.pos[0] + e.n[0] * 1.3, e.pos[2] + e.n[2] * 1.3]]; while (droga.length && Math.hypot(droga[0][0] - w.p.x, droga[0][1] - w.p.z) > 0.3 && n - od < 14 * FPS) await klatka(); raport.push(`${s0()} ${w.tu}`); };
  const skok = async (sala, m, poz) => { chceCzern = 1; while (czern < 1) await klatka(); droga = []; await w.skocz(sala, m, true); w.nad = null; if (poz) { w.p.set(...poz[0]); w.yaw = poz[1]; w.pitch = poz[2] ?? 0; } vy = vp = 0; w.v.set(0, 0, 0); cel = { kat: [w.yaw, w.pitch] }; for (let i = 0; i < 3; i++) w.tick(1e-4); chceCzern = 0; raport.push(`${s0()} skok ${sala}`); };
  const pisz = (a, b) => { napis = { a, b, od: n }; };
  try { await (eval(o.trasa))({ w, a, idz, drzwi, skok, czekaj, pisz, PI, koniec: async () => { chceCzern = 1; for (let i = 0; i < FPS * 0.8; i++) await klatka(); } }); } catch (e) { raport.push('BLAD ' + e.stack); }
  if (enc) { await enc.flush(); await wyslij(); } if (off) { off.resume(); const b = await gotowy, N = Math.round(n / FPS * 48000), q = new Float32Array(N * 2), L = b.getChannelData(0), P = b.getChannelData(1); for (let i = 0; i < N; i++) { q[2 * i] = L[i]; q[2 * i + 1] = P[i]; } await fetch('/dzwiek', { method: 'POST', body: q.buffer }); }
  return { klatek: n, sekund: n / FPS, raport };
}
