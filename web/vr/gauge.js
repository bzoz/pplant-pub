// Miernik karty graficznej: ile pamieci zajmuja tekstury, bufory i cienie oraz ile czasu biora shadery. Wlacza go dopisek `?diagnoza`.
const G = WebGL2RenderingContext.prototype;
const SIZE = new Map([[G.RGBA8, 4], [G.SRGB8_ALPHA8, 4], [G.RGB8, 4], [G.SRGB8, 4], [G.RGBA, 4], [G.RGB, 4], [G.RG8, 2], [G.R8, 1], [G.LUMINANCE, 1], [G.ALPHA, 1], [G.RGBA16F, 8], [G.RGBA32F, 16], [G.RG16F, 4], [G.RG32F, 8], [G.R16F, 2], [G.R32F, 4], [G.R11F_G11F_B10F, 4], [G.RGB10_A2, 4], [G.DEPTH_COMPONENT16, 2], [G.DEPTH_COMPONENT24, 4], [G.DEPTH_COMPONENT32F, 4], [G.DEPTH24_STENCIL8, 4], [G.DEPTH_COMPONENT, 4], [G.R32UI, 4], [G.RGBA32UI, 16]]);
const MB = 1 / 1048576, NAMES = Object.fromEntries(['RGBA8', 'SRGB8_ALPHA8', 'RGB8', 'RG8', 'R8', 'RGBA16F', 'RGBA32F', 'RG16F', 'RG32F', 'R16F', 'DEPTH_COMPONENT16', 'DEPTH_COMPONENT24', 'DEPTH_COMPONENT32F', 'DEPTH24_STENCIL8'].map(k => [G[k], k]));

/** Podlacza sie pod kontekst `gl` i liczy wszystko, co na nim powstaje. */
export function gauge(gl) {
  const all = new Map(), bound = new Map(), now = { shaders: 0, programs: 0, wait: 0, peak: 0, sum: 0 }; let unit = gl.TEXTURE0;
  const wrap = (k, f) => { const was = gl[k].bind(gl); gl[k] = (...a) => { const r = was(...a); f(a, r); return r; }; };
  const put = (o, bytes, note) => { if (!o) return; now.sum += bytes - (all.get(o)?.bytes ?? 0); all.set(o, { bytes, note }); now.peak = Math.max(now.peak, now.sum); };
  const drop = o => { const q = all.get(o); if (q) { now.sum -= q.bytes; all.delete(o); } };
  const face = t => t >= gl.TEXTURE_CUBE_MAP_POSITIVE_X && t < gl.TEXTURE_CUBE_MAP_POSITIVE_X + 6 ? gl.TEXTURE_CUBE_MAP : t;
  const tex = t => bound.get(unit * 8 + (face(t) & 7) + face(t) * 65536), name = f => NAMES[f] ?? `0x${f.toString(16)}`;
  const level = (f, w, h, d, n) => { let s = 0; for (let i = 0; i < n; i++) s += Math.max(1, w >> i) * Math.max(1, h >> i) * d; return s * (SIZE.get(f) ?? 4); };
  wrap('activeTexture', ([u]) => { unit = u; });
  wrap('bindTexture', ([t, o]) => { bound.set(unit * 8 + (t & 7) + t * 65536, o); });
  wrap('texStorage2D', ([t, n, f, w, h]) => put(tex(t), level(f, w, h, t === gl.TEXTURE_CUBE_MAP ? 6 : 1, n), `${w}x${h} ${name(f)}${n > 1 ? ' z mipmapami' : ''}`));
  wrap('texStorage3D', ([t, n, f, w, h, d]) => put(tex(t), level(f, w, h, d, n), `${w}x${h}x${d} ${name(f)}${n > 1 ? ' z mipmapami' : ''}`));
  wrap('texImage2D', a => { if (a[1] !== 0) return; const [t, , f] = a, [w, h] = a.length > 6 ? [a[3], a[4]] : [a[5]?.width ?? 1, a[5]?.height ?? 1]; put(tex(t), level(f, w, h, 1, 1), `${w}x${h} ${name(f)}`); });
  wrap('texImage3D', ([t, n, f, w, h, d]) => { if (n === 0) put(tex(t), level(f, w, h, d, 1), `${w}x${h}x${d} ${name(f)}`); });
  wrap('generateMipmap', ([t]) => { const o = tex(t), q = all.get(o); if (q && !q.note.includes('mipmap')) put(o, q.bytes * 4 / 3, `${q.note} z mipmapami`); });
  let rb = null; wrap('bindRenderbuffer', ([, o]) => { rb = o; });
  wrap('renderbufferStorage', ([, f, w, h]) => put(rb, level(f, w, h, 1, 1), `bufor ${w}x${h} ${name(f)}`));
  wrap('renderbufferStorageMultisample', ([, n, f, w, h]) => put(rb, level(f, w, h, Math.max(1, n), 1), `bufor ${w}x${h} ${name(f)} ${n}x`));
  const buf = new Map(); let vao = null; wrap('bindVertexArray', ([o]) => { vao = o; }); const slot = t => t === gl.ELEMENT_ARRAY_BUFFER ? vao ?? t : t;
  wrap('bindBuffer', ([t, o]) => { buf.set(slot(t), o); });
  wrap('bufferData', ([t, d]) => put(buf.get(slot(t)), typeof d === 'number' ? d : d?.byteLength ?? 0, 'geometria'));
  for (const k of ['deleteTexture', 'deleteRenderbuffer', 'deleteBuffer']) wrap(k, ([o]) => drop(o));
  wrap('compileShader', () => { now.shaders++; }); wrap('linkProgram', () => { now.programs++; });
  // Odpowiedz na te pytania przychodzi dopiero, gdy sterownik skonczy, wiec to jest czas kompilacji.
  for (const k of ['getProgramParameter', 'getProgramInfoLog', 'getShaderInfoLog', 'getShaderParameter', 'getActiveUniform']) { const was = gl[k].bind(gl); gl[k] = (...a) => { const t = performance.now(), r = was(...a); now.wait += performance.now() - t; return r; }; }
  return {
    now, forget() { all.clear(); now.sum = 0; },
    /** Obraz na ekranie: barwa i glebokosc razy probki antyaliasingu, a do tego gotowy obraz i dwa, ktorymi zmienia sie ze strona. */
    screen() { const w = gl.drawingBufferWidth, h = gl.drawingBufferHeight, n = Math.max(1, gl.getParameter(gl.SAMPLES)); return { w, h, n, bytes: w * h * (n > 1 ? 8 * n + 4 + 8 : 8 + 8) }; },
    total() { return (now.sum + this.screen().bytes) * MB; },
    list() {
      const m = new Map(); for (const { bytes, note } of all.values()) { const q = m.get(note) ?? { n: 0, mb: 0 }; q.n++; q.mb += bytes * MB; m.set(note, q); }
      const s = this.screen(); m.set(`ekran ${s.w}x${s.h}, ${s.n} próbek`, { n: 1, mb: s.bytes * MB });
      return [...m].map(([note, q]) => ({ note, ...q })).sort((a, b) => b.mb - a.mb);
    },
  };
}
