// Tablice przy urzadzeniach: nazwa i liczby z modelu, takie same jak na schemacie. Wszystkie leza na jednym obrazku i w jednej siatce; od nowa rysuja sie tylko
// te, ktorych liczby sie zmienily, i tylko w poblizu gracza. Przeplywomierze na rurach (`zegar`) sa dwa razy wyzsze: maja tarcze ze skala, liczbe z modelu
// i szklo wirnika, a wskazowka i wirnik sa brylami z `opisy.js`.
import * as THREE from 'three';
import { tier } from '../tier.js';
import { tr, isEnglish } from '../words.js';
import { ZEGAR } from '../opisy.js';

const TLO = '#101a28', RAMKA = '#5d7489', NAZWA = '#ffffff', OPIS = '#a9bccd', LICZBA = '#ffffff', ZASIEG = 26, TARCZA = '#f3f0e4', KRESKA = '#1c2430';
/** Liczba tak zapisana, jak w modelu (`num`): dwa miejsca ponizej dziesieciu, po polsku z przecinkiem. */
const liczba = v => { const s = (Math.abs(v) < 0.005 ? 0 : v).toFixed(Math.abs(v) < 10 ? 2 : 0).replace('-', '−'); return isEnglish() ? s : s.replace('.', ','); };
export class Wskazniki {
  constructor(lista) {
    const S = this.S = tier.light ? 5 : 8, w = this.w = 44 * S, h = this.h = 17.5 * S, kol = this.kol = Math.floor(2048 / w), c = this.c = document.createElement('canvas'); this.lista = lista; this.bylo = lista.map(() => null); this.czas = 0;
    // Zwykle tablice po kolei, a pod nimi przeplywomierze, kazdy na dwoch wierszach. Obrazek idzie na karte przy kazdej zmianie liczb, wiec ma tylko tyle wierszy, ile trzeba.
    const zwykle = lista.filter(t => !t.zegar).length, rzad = Math.ceil(zwykle / kol), zegary = lista.length - zwykle, wiersze = rzad + 2 * Math.ceil(zegary / kol); let n = 0, m = 0; this.gdzie = lista.map(t => t.zegar ? [(m % kol) * w, (rzad + 2 * Math.floor(m++ / kol)) * h, 2 * h] : [(n % kol) * w, Math.floor(n++ / kol) * h, h]); c.width = THREE.MathUtils.ceilPowerOfTwo(Math.min(kol, Math.max(zwykle, zegary)) * w); c.height = Math.ceil(wiersze * h / 4) * 4; this.g = c.getContext('2d');
    const P = [], U = [], I = []; lista.forEach((t, k) => { const [x, y, H] = this.gdzie[k], b = P.length / 3, C = Math.cos(t.yaw ?? 0), Z = Math.sin(t.yaw ?? 0); for (const [a, d] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) { P.push(t.x + C * a * t.w / 2, t.y + d * t.h / 2, t.z - Z * a * t.w / 2); U.push((x + (a + 1) / 2 * w) / c.width, 1 - (y + (1 - d) / 2 * H) / c.height); } I.push(b, b + 1, b + 2, b, b + 2, b + 3); });
    const G = new THREE.BufferGeometry(); G.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); G.setAttribute('uv', new THREE.Float32BufferAttribute(U, 2)); G.setIndex(I); const map = this.map = new THREE.CanvasTexture(c); map.colorSpace = THREE.SRGBColorSpace; map.anisotropy = 4; this.mesh = new THREE.Mesh(G, new THREE.MeshBasicMaterial({ map, side: THREE.DoubleSide })); this.mesh.material.addEventListener('dispose', () => map.dispose());
  }
  /** `p`: gdzie stoi gracz, w jednostkach rysunku. */
  tick(dt, plant, p, U, zaraz = false) {
    if ((this.czas -= dt) > 0 && !zaraz) return; this.czas = 0.6; let zmiana = false;
    this.lista.forEach((t, k) => {
      if (this.bylo[k] !== null && !zaraz && Math.hypot(t.x - p.x, t.y - p.y, t.z - p.z) > ZASIEG * U) return;
      if (t.zegar) { const v = plant.S[t.flow], stan = Math.abs(v) < 0.0005 * t.max ? 'stoi' : v < 0 ? 'wstecz' : 'płynie', klucz = tr(stan) + liczba(v); if (klucz !== this.bylo[k]) { this.bylo[k] = klucz; zmiana = true; this._zegar(k, t, v, stan); } return; }
      const q = JSON.parse(plant.model.info(t.id) ?? '{}'), rows = (q.rows ?? []).slice(0, 3), nazwa = q.name || tr(t.nazwa), klucz = nazwa + JSON.stringify(rows); if (klucz === this.bylo[k]) return; this.bylo[k] = klucz; zmiana = true; this._rysuj(k, nazwa, rows);
    }); if (zmiana) this.map.needsUpdate = true;
  }
  _pismo(t, px, waga, max) { const { g } = this; g.font = `${waga} ${px}px Barlow, system-ui, sans-serif`; const m = g.measureText(t).width; if (m > max) g.font = `${waga} ${px * max / m}px Barlow, system-ui, sans-serif`; }
  _tlo(x, y, w, h) { const { g, S } = this; g.fillStyle = TLO; g.fillRect(x, y, w, h); g.strokeStyle = RAMKA; g.lineWidth = 0.5 * S; g.strokeRect(x + 0.35 * S, y + 0.35 * S, w - 0.7 * S, h - 0.7 * S); g.textBaseline = 'middle'; }
  _rysuj(k, nazwa, rows) {
    const { g, S, w } = this, [x, y, h] = this.gdzie[k], pismo = (...a) => this._pismo(...a); this._tlo(x, y, w, h);
    const n = rows.length; g.fillStyle = NAZWA; g.textAlign = 'center'; if (!n) { pismo(nazwa, 6 * S, 600, w - 4 * S); g.fillText(nazwa, x + w / 2, y + h / 2); return; } pismo(nazwa, 4.2 * S, 600, w - 4 * S); g.fillText(nazwa, x + w / 2, y + 3.2 * S); g.fillStyle = RAMKA; g.fillRect(x + 2 * S, y + 5.6 * S, w - 4 * S, 0.25 * S);
    const e = (17 - 6) / n; rows.forEach(([a, b], j) => { const Y = y + (6 + e * (j + 0.5)) * S, px = Math.min(n > 1 ? 4 : 6.5, e * 1.05) * S; g.textAlign = 'right'; g.fillStyle = LICZBA; pismo(b, px, 600, w * 0.52); const L = g.measureText(b).width; g.fillText(b, x + w - 2 * S, Y); g.textAlign = 'left'; g.fillStyle = OPIS; pismo(a, 2.9 * S, 500, w - L - 6 * S); g.fillText(a, x + 2 * S, Y); });
  }
  /** Przeplywomierz: nazwa rury i dokad idzie, tarcza ze skala do `max`, ciemne szklo wirnika, a pod nimi liczba, strzalka i slowo. */
  _zegar(k, t, v, stan) {
    const { g, S, w } = this, [x, y, h] = this.gdzie[k], X = x + w / 2, Y = y + h / 2, [tx, ty, r] = ZEGAR.tarcza, [kx, ky, kr] = ZEGAR.szklo, cx = X + tx * S, cy = Y - ty * S, sx = X + kx * S, dol = y + h - 3.6 * S, kolo = (a, b, q, f) => { g.fillStyle = f; g.beginPath(); g.arc(a, b, q * S, 0, 7); g.fill(); }, kat = q => -(ZEGAR.od - ZEGAR.kat * q) * Math.PI / 180;
    this._tlo(x, y, w, h); g.textAlign = 'center'; g.fillStyle = NAZWA; this._pismo(tr(t.nazwa), 3.9 * S, 600, w - 3 * S); g.fillText(tr(t.nazwa), X, y + (t.dokad ? 2.9 : 4) * S); if (t.dokad) { g.fillStyle = OPIS; this._pismo(tr(t.dokad), 2.7 * S, 500, w - 3 * S); g.fillText(tr(t.dokad), X, y + 6 * S); }
    kolo(cx, cy, r + 0.3, TARCZA); g.strokeStyle = KRESKA; for (let j = 0; j <= 20; j++) { const a = kat(j / 20), d = j % 5 ? 1.2 : 2.2; g.lineWidth = (j % 5 ? 0.3 : 0.6) * S; g.beginPath(); for (const q of [r - 0.9, r - 0.9 - d]) g.lineTo(cx + q * S * Math.cos(a), cy + q * S * Math.sin(a)); g.stroke(); }
    g.fillStyle = KRESKA; for (const [q, s] of [[0, '0'], [1, String(t.max)]]) { this._pismo(s, 2.2 * S, 600, 5.4 * S); g.fillText(s, cx + (q ? 3.9 : -4.4) * S, cy + 5.9 * S); } this._pismo('kg/s', 2.3 * S, 500, 9 * S); g.fillText('kg/s', cx, cy + 3.4 * S); kolo(sx, Y - ky * S, kr + 0.3, '#070c13');
    // Strzalka mowi, w ktora strone; przy cofaniu odwraca sie, a gdy nic nie plynie, znika.
    const s = tr(stan), barwa = { płynie: '#7fdc8c', stoi: '#f0b23a', wstecz: '#ff6a55' }[stan]; this._pismo(s, 3.6 * S, 600, 10.5 * S); const L = g.measureText(s).width, A = v && stan !== 'stoi' ? 2.1 * S : 0, od = sx - (L + (A ? 2 * A + 1.2 * S : 0)) / 2; g.fillStyle = barwa; g.textAlign = 'left'; g.fillText(s, od, dol); g.textAlign = 'center';
    if (A) { g.save(); g.translate(od + L + 1.2 * S + A, dol - 0.3 * S); g.rotate({ prawo: 0, lewo: Math.PI, gora: -Math.PI / 2, dol: Math.PI / 2 }[t.strzalka] + (v < 0 ? Math.PI : 0)); g.beginPath(); for (const [a, b] of [[1, 0], [0, -0.85], [0, -0.32], [-1, -0.32], [-1, 0.32], [0, 0.32], [0, 0.85]]) g.lineTo(a * A, b * A); g.closePath(); g.fill(); g.restore(); }
    g.fillStyle = LICZBA; const ile = `${liczba(v)} kg/s`; this._pismo(ile, 5 * S, 700, 23 * S); g.fillText(ile, cx, dol);
  }
}
