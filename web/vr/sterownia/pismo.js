// Napisy, kreski i znaki na tablicach: jeden obrazek z odleglosciami od krawedzi liter, wiec litera jest ostra z kazdej odleglosci,
// a cale pismo sali to jedno wywolanie rysowania.
import { sub, norm } from './bryla.js';

const CELL = 64, FONT = 44, PAD = 9, REACH = 9, WIDE = 1024;
const SIGNS = ' !"#%&\'()*+,-./0123456789:;<=>?ABCDEFGHIJKLMNOPQRSTUVWXYZ[]_abcdefghijklmnopqrstuvwxyz|~−°±²³·×÷–—…„”“’→←↑↓▲▼●ĄĆĘŁŃÓŚŹŻąćęłńóśźżΔΣΩαβγµ≥≤√‰';
/** Znaki ze schematow, rysowane w kwadracie -1..1. */
const DRAW = {
  bar: g => g.fillRect(-1.2, -0.5, 2.4, 1), disc: g => { g.arc(0, 0, 0.72, 0, 7); g.fill(); }, ring: g => { g.arc(0, 0, 0.66, 0, 7); g.lineWidth = 0.16; g.stroke(); }, square: g => g.fillRect(-0.7, -0.7, 1.4, 1.4),
  pump: g => { g.arc(0, 0, 0.66, 0, 7); g.lineWidth = 0.14; g.stroke(); g.beginPath(); g.moveTo(-0.28, -0.5); g.lineTo(0.6, 0); g.lineTo(-0.28, 0.5); g.closePath(); g.fill(); },
  valve: g => { g.moveTo(-0.72, -0.42); g.lineTo(0.72, 0.42); g.lineTo(0.72, -0.42); g.lineTo(-0.72, 0.42); g.closePath(); g.fill(); },
  arrow: g => { g.moveTo(-0.5, -0.5); g.lineTo(0.62, 0); g.lineTo(-0.5, 0.5); g.closePath(); g.fill(); },
  turbine: g => { g.moveTo(-0.7, -0.28); g.lineTo(0.7, -0.68); g.lineTo(0.7, 0.68); g.lineTo(-0.7, 0.28); g.closePath(); g.lineWidth = 0.13; g.stroke(); },
  wave: g => { g.arc(0, 0, 0.66, 0, 7); g.lineWidth = 0.13; g.stroke(); g.beginPath(); for (let k = 0; k <= 20; k++) g[k ? 'lineTo' : 'moveTo'](-0.42 + 0.042 * k, -0.24 * Math.sin(k / 20 * 6.283)); g.lineWidth = 0.12; g.stroke(); },
  bolt: g => { g.moveTo(0.16, -0.72); g.lineTo(-0.44, 0.1); g.lineTo(-0.05, 0.1); g.lineTo(-0.18, 0.72); g.lineTo(0.44, -0.14); g.lineTo(0.04, -0.14); g.closePath(); g.fill(); },
};

/** Odleglosc od krawedzi, algorytm Felzenszwalba po wierszach i kolumnach. */
function spread(f, n, m) {
  const d = new Float64Array(Math.max(n, m)), v = new Int16Array(Math.max(n, m)), z = new Float64Array(Math.max(n, m) + 1), row = (at, step, len) => {
    for (let q = 0; q < len; q++) d[q] = f[at + q * step]; let k = 0; v[0] = 0; z[0] = -1e20; z[1] = 1e20;
    for (let q = 1; q < len; q++) { let s; do { const r = v[k]; s = (d[q] - d[r] + q * q - r * r) / (q - r) / 2; } while (s <= z[k] && --k > -1); k++; v[k] = q; z[k] = s; z[k + 1] = 1e20; }
    k = 0; for (let q = 0; q < len; q++) { while (z[k + 1] < q) k++; const r = q - v[k]; f[at + q * step] = d[v[k]] + r * r; }
  }; for (let x = 0; x < n; x++) row(x, n, m); for (let y = 0; y < m; y++) row(y * n, 1, n);
}

let sheet = null;
/** Obrazek z literami liczy sie raz na strone. */
export async function letters() {
  if (sheet) return sheet; const face = new FontFace('Barlow', `url(${new URL('../font/Barlow-SemiBold.ttf', import.meta.url)})`, { weight: 600 }); try { document.fonts.add(await face.load()); } catch { /* zostaje pismo systemowe */ }
  const all = [...new Set(SIGNS)].concat(Object.keys(DRAW)), per = WIDE / CELL, rows = Math.ceil(all.length / per), H = rows * CELL, out = new Uint8Array(WIDE * H), at = {};
  const c = document.createElement('canvas'); c.width = c.height = CELL; const g = c.getContext('2d', { willReadFrequently: true }); g.font = `600 ${FONT}px Barlow, system-ui, sans-serif`; g.textBaseline = 'alphabetic';
  all.forEach((s, k) => {
    const x0 = k % per * CELL, y0 = Math.floor(k / per) * CELL, own = s.length > 1; g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, CELL, CELL); g.fillStyle = g.strokeStyle = '#000'; let wide = 0;
    if (own) { g.setTransform(CELL * 0.36, 0, 0, CELL * 0.36, CELL / 2, CELL / 2); g.beginPath(); DRAW[s](g); g.setTransform(1, 0, 0, 1, 0, 0); } else { wide = g.measureText(s).width; g.fillText(s, PAD, CELL - PAD - 10); }
    const a = g.getImageData(0, 0, CELL, CELL).data, n = CELL * CELL, o = new Float64Array(n), i = new Float64Array(n); for (let q = 0; q < n; q++) { const v = a[4 * q + 3] / 255; o[q] = v >= 1 ? 0 : v <= 0 ? 1e20 : Math.max(0, 0.5 - v) ** 2; i[q] = v >= 1 ? 1e20 : v <= 0 ? 0 : Math.max(0, v - 0.5) ** 2; }
    spread(o, CELL, CELL); spread(i, CELL, CELL); for (let q = 0; q < n; q++) { const d = Math.sqrt(i[q]) - Math.sqrt(o[q]); out[(y0 + Math.floor(q / CELL)) * WIDE + x0 + q % CELL] = Math.max(0, Math.min(255, 127.5 + d / REACH * 127.5)); }
    at[s] = { x: x0, y: y0, wide };
  });
  return sheet = { data: out, w: WIDE, h: H, at };
}
export const letterMap = (THREE, s) => { const t = new THREE.DataTexture(s.data, s.w, s.h, THREE.RedFormat, THREE.UnsignedByteType); t.magFilter = THREE.LinearFilter; t.minFilter = THREE.LinearMipmapLinearFilter; t.generateMipmaps = true; t.anisotropy = 8; t.unpackAlignment = 1; t.needsUpdate = true; return t; };

const rgb = h => [h >> 16 & 255, h >> 8 & 255, h & 255];
/** Pismo lezace na plytach (`Face`). Wielkosc to wysokosc duzej litery w metrach. */
export class Ink {
  constructor(sheet) { this.s = sheet; this.p = []; this.uv = []; this.c = []; this.l = []; this.n = 0; }
  _quad(face, q, cell, uv, color, z, glow) {
    const c = rgb(color), a = this.s.at[cell] ?? this.s.at['?']; q.forEach(([x, y], k) => { this.p.push(...face.place.at(x, y, z)); this.uv.push((a.x + uv[k][0]) / this.s.w, (a.y + uv[k][1]) / this.s.h); this.c.push(c[0], c[1], c[2], glow); this.l.push(face, x, y); }); this.n += 4;
  }
  width(s, size) { let w = 0; for (const ch of s) w += (this.s.at[ch] ?? this.s.at['?']).wide; return w * size / (FONT * 0.7); }
  text(face, s, x, y, size, { color = 0x1c1f22, align = 'center', room = 0, z = 0.0005, glow = 0, up = false, lead = 1.55 } = {}) {
    s = String(s); const lines = s.split('\n'); if (lines.length > 1) { let k = 1; if (room) for (const q of lines) k = Math.min(k, room / Math.max(1e-6, this.width(q, size))); size *= Math.min(1, k); lines.forEach((q, j) => this.text(face, q, x - (up ? ((lines.length - 1) / 2 - j) * size * lead : 0), y + (up ? 0 : ((lines.length - 1) / 2 - j) * size * lead), size, { color, align, z, glow, up })); return size; }
    let w = this.width(s, size); if (room && w > room) { size *= room / w; w = room; } const e = size / (FONT * 0.7); let at = align === 'center' ? -w / 2 : align === 'right' ? -w : 0; const base = CELL - PAD - 10;
    for (const ch of s) {
      const a = this.s.at[ch] ?? this.s.at['?']; if (ch !== ' ') {
        const u0 = PAD - 6, u1 = Math.min(CELL, PAD + a.wide + 6), v0 = 2, v1 = CELL - 2, X = u => at + (u - PAD) * e, Y = v => (base - v) * e - size / 2, q = [[u0, v1], [u1, v1], [u1, v0], [u0, v0]];
        this._quad(face, q.map(([u, v]) => up ? [x - Y(v), y + X(u)] : [x + X(u), y + Y(v)]), ch, q, color, z, glow);
      } at += a.wide * e;
    } return size;
  }
  /** Napis lamany do szerokosci `room`, najwyzej `most` wierszy. */
  wrap(s, size, room, most = 3) { const out = []; let line = ''; for (const w of s.split(' ')) { const t = line ? `${line} ${w}` : w; if (line && this.width(t, size) > room && out.length < most - 1) { out.push(line); line = w; } else line = t; } out.push(line); return out.join('\n'); }
  line(face, x0, y0, x1, y1, t, color = 0x1c1f22, { z = 0.0004, glow = 0, cap = 0 } = {}) {
    const d = norm(sub([x1, y1, 0], [x0, y0, 0])), n = [-d[1] * t * 0.75, d[0] * t * 0.75], k = CELL / 2, a = 24 * 0.72 * 1.0, q = [[x0 - d[0] * cap + -n[0], y0 - d[1] * cap - n[1]], [x1 + d[0] * cap - n[0], y1 + d[1] * cap - n[1]], [x1 + d[0] * cap + n[0], y1 + d[1] * cap + n[1]], [x0 - d[0] * cap + n[0], y0 - d[1] * cap + n[1]]];
    this._quad(face, q, 'bar', [[k - 4, k + a], [k + 4, k + a], [k + 4, k - a], [k - 4, k - a]], color, z, glow);
  }
  path(face, pts, t, color, o) { for (let k = 0; k + 1 < pts.length; k++) this.line(face, ...pts[k], ...pts[k + 1], t, color, { cap: t / 2, ...o }); }
  frame(face, x0, y0, x1, y1, t, color, o) { this.path(face, [[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]], t, color, o); }
  fill(face, x0, y0, x1, y1, color, { z = 0.0003, glow = 0 } = {}) { const k = CELL / 2; this._quad(face, [[x0, y0], [x1, y0], [x1, y1], [x0, y1]], 'bar', [[k, k], [k, k], [k, k], [k, k]], color, z, glow); }
  /** Znak ze schematu wpisany w kolo o promieniu `r`. */
  sign(face, name, x, y, r, color = 0x1c1f22, { turn = 0, z = 0.0005, glow = 0 } = {}) { const e = r / 0.72 / 0.36 / 2, c = Math.cos(turn) * e, s = Math.sin(turn) * e, m = CELL; this._quad(face, [[x - c + s, y - s - c], [x + c + s, y + s - c], [x + c - s, y + s + c], [x - c - s, y - s + c]], name, [[0, m], [m, m], [m, 0], [0, 0]], color, z, glow); }
  geometry(THREE) {
    // Miejsce na mapie swiatla plyta zna dopiero po jej ulozeniu, wiec pyta sie o nie tutaj.
    const g = new THREE.BufferGeometry(), i = new Uint32Array(this.n / 4 * 6), l = new Float32Array(this.n * 2); for (let q = 0; q < this.n; q++) l.set(this.l[3 * q].light(this.l[3 * q + 1], this.l[3 * q + 2]), 2 * q); for (let q = 0; q < this.n / 4; q++) i.set([4 * q, 4 * q + 1, 4 * q + 2, 4 * q, 4 * q + 2, 4 * q + 3], 6 * q);
    g.setAttribute('position', new THREE.BufferAttribute(new Float32Array(this.p), 3)); g.setAttribute('uv', new THREE.BufferAttribute(new Float32Array(this.uv), 2)); g.setAttribute('aCoat', new THREE.BufferAttribute(new Uint8Array(this.c), 4, true)); g.setAttribute('aLight', new THREE.BufferAttribute(l, 2)); g.setIndex(new THREE.BufferAttribute(i, 1)); return g;
  }
}
