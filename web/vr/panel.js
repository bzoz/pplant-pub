// Panel w swiecie 3D: rysowany na plotnie, obslugiwany promieniem albo palcem. Do tego karta z liczbami elementu.
import * as THREE from 'three';
import { tr } from './words.js';

const INK = '#eef3fc', DIM = '#93a5c6', BACK = '#0b1730', FIELD = '#152648', EDGE = '#2c4373', ACCENT = '#ffd23f', RED = ['', '#5a2430', '#d92d2d', '#a33a16'];
const font = (px, w = 600) => `${w} ${px}px Barlow, system-ui, sans-serif`;

class Sheet {
  constructor(w, h, metres) {
    this.w = w; this.h = h; this.canvas = document.createElement('canvas'); this.canvas.width = w; this.canvas.height = h; this.g = this.canvas.getContext('2d');
    this.texture = new THREE.CanvasTexture(this.canvas); this.texture.colorSpace = THREE.SRGBColorSpace; this.texture.anisotropy = 4;
    this.size = [metres, metres * h / w];
    this.mesh = new THREE.Mesh(new THREE.PlaneGeometry(...this.size), new THREE.MeshBasicMaterial({ map: this.texture, transparent: true, toneMapped: false, side: THREE.DoubleSide }));
    this.mesh.renderOrder = 20;
  }
  card(h = this.h, r = 34) { const g = this.g; g.clearRect(0, 0, this.w, this.h); g.fillStyle = 'rgba(11,23,48,.96)'; g.beginPath(); g.roundRect(3, 3, this.w - 6, h - 6, r); g.fill(); g.lineWidth = 3; g.strokeStyle = EDGE; g.stroke(); }
  text(s, x, y, px, color = INK, align = 'left', w = 600, room = 1e9) { const g = this.g; g.font = font(px, w); while (g.measureText(s).width > room && px > 14) g.font = font(--px, w); g.fillStyle = color; g.textAlign = align; g.textBaseline = 'middle'; g.fillText(s, x, y); return g.measureText(s).width; }
}

export class Panel extends Sheet {
  constructor(app) { super(1000, 1330, 0.42); this.app = app; this.hot = null; this.widgets = []; this.key = ''; this.mesh.visible = false; }
  /** Opis panelu; te same dzialania maja przelaczniki na stronie. */
  _build() {
    const a = this.app, l = [], P = 48, W = this.w - 2 * P;
    l.push({ kind: 'button', x: P, y: 44, w: 92, h: 92, label: '‹', act: () => a.choose(-1), big: true }, { kind: 'title', x: P + 104, y: 44, w: W - 208, h: 92, label: a.title() }, { kind: 'button', x: P + W - 92, y: 44, w: 92, h: 92, label: '›', act: () => a.choose(1), big: true });
    const tabs = a.tabs(), c = a.control(); let y = 160;
    if (tabs.length > 1) { tabs.forEach((k, n) => l.push({ kind: 'tab', x: P + n * W / 2, y, w: W / 2, h: 84, label: tr(k === 'cuts' ? a.walk?.on ? 'Miejsca' : 'Przekroje' : 'Sterowanie'), on: a.tab === k, act: () => a.setTab(k) })); y += 106; }
    if (a.walk?.on && a.tab === 'cuts') l.push(...a.walk.rece.widgety(P, W, y)); else if (a.tab === 'cuts') {
      for (const k of a.cuts()) { l.push({ kind: 'switch', x: P, y, w: W, h: 88, label: tr(a.cutName(k)), on: a.plant.on[k], act: () => a.toggle(k) }); y += 98; }
      l.push({ kind: 'button', x: P, y: y + 4, w: W / 2 - 8, h: 88, label: tr('Wszystko całe'), act: () => a.all(false) }, { kind: 'button', x: P + W / 2 + 8, y: y + 4, w: W / 2 - 8, h: 88, label: tr('Wszystko w przekroju'), act: () => a.all(true) }); y += 112;
      l.push({ kind: 'slider', x: P, y, w: W, h: 128, label: tr('Miejsce cięcia'), value: a.slide(), middle: true, act: v => a.setSlide(v) });
    } else {
      const wide = c.drives ? W * 0.62 : 0, half = (W - 12) / 2;
      if (c.drives) l.push({ kind: 'button', x: P, y, w: wide - 12, h: 104, label: tr(c.scram ? 'Pręty w rdzeniu' : 'SCRAM'), red: c.scram ? 1 : 2, act: () => a.scram() });
      l.push({ kind: 'button', x: P + wide, y, w: W - wide, h: 104, label: tr('Od nowa'), on: c.spent, act: () => a.again() }); y += 120;
      if (c.drives) { l.push({ kind: 'slider', x: P, y, w: W, h: 122, label: tr('Moc zadana'), note: `${Math.round(c.target * 100)}%, ${tr('jest')} ${Math.round(c.power * 100)}%`, value: (c.target - 0.05) / 0.95, act: v => a.setPower(v) }); y += 134; }
      c.faults.forEach((f, n) => l.push({ kind: 'button', x: P + (n & 1) * (half + 12), y: y + (n >> 1) * 90, w: half, h: 80, label: f.name, red: f.on ? 3 : 0, off: f.off, act: () => a.fault(f.key) })); y += Math.ceil(c.faults.length / 2) * 90 + 26;
      // Podpowiedz albo ostatnie zdarzenia: tyle wierszy, ile zostalo miejsca nad tempem.
      const hint = a.hint(); if (hint) { l.push({ kind: 'text', x: P, y, w: W, h: 36, label: hint, color: ACCENT }); y += 48; } const room = Math.max(0, Math.floor((1020 - y) / 42)); c.events.slice(0, room).forEach(([t, s], n) => l.push({ kind: 'text', x: P, y: y + n * 42, w: W, h: 36, label: `${t}  ${s}`, color: n ? DIM : INK }));
    }
    l.push({ kind: 'text', x: P, y: 1032, w: W, h: 36, label: a.clock(), color: DIM }); y = 1080; const paces = [0, 1, 10, 60, 600], q = (W - 48) / 5; paces.forEach((v, k) => l.push({ kind: 'button', x: P + k * (q + 12), y, w: q, h: 84, label: v ? `${v}×` : tr('Pauza'), on: a.pace === v, act: () => a.setPace(v) })); y += 98;
    const more = a.walk?.on ? [['Wróć do makiety', () => a.walk.wyjdz()], ['Wyjdź', () => a.leave()]] : [a.xr?.mode === 'vr' && a.inside ? ['Wejdź do środka', () => a.inside()] : null, ['Przywróć położenie', () => a.reset()], a.placing !== undefined ? ['Postaw na stole', () => a.place()] : null, ['Wyjdź', () => a.leave()]].filter(Boolean), m = (W - 12 * (more.length - 1)) / more.length;
    more.forEach(([s, act], k) => l.push({ kind: 'button', x: P + k * (m + 12), y, w: m, h: 84, label: tr(s), act }));
    return l;
  }
  draw(force) {
    const l = this.widgets = this._build(), key = this.app.measure() + JSON.stringify(l) + this.hot?.label + this.hot?.kind;
    if (!force && key === this.key) return; this.key = key;
    this.card(); const speed = this.app.measure(); if (speed) this.text(speed, this.w / 2, this.h - 32, 26, DIM, 'center', 500);
    for (const q of l) {
      const g = this.g, hot = this.hot && this.hot.x === q.x && this.hot.y === q.y, m = q.y + q.h / 2;
      if (q.kind === 'title') { this.text(q.label, q.x + q.w / 2, m, 46, INK, 'center', 600, q.w); continue; }
      if (q.kind === 'text') { this.text(q.label, q.x + 4, m, 32, q.color, 'left', 500, q.w - 8); continue; }
      if (q.kind === 'tab') {
        this.text(q.label, q.x + q.w / 2, m, 42, q.on || hot ? INK : DIM, 'center', 600, q.w - 20);
        g.fillStyle = q.on ? ACCENT : hot ? '#5a719f' : EDGE; g.fillRect(q.x, q.y + q.h - (q.on ? 7 : 3), q.w, q.on ? 7 : 3);
      } else if (q.kind === 'button') {
        const lit = hot && !q.off; g.globalAlpha = q.off ? 0.4 : 1; g.fillStyle = q.on ? ACCENT : q.red ? RED[q.red] : lit ? '#24407a' : FIELD; g.beginPath(); g.roundRect(q.x, q.y, q.w, q.h, 20); g.fill(); g.lineWidth = lit ? 5 : 2.5; g.strokeStyle = lit ? ACCENT : q.red ? '#ff7a62' : EDGE; g.stroke();
        this.text(q.label, q.x + q.w / 2, m + (q.big ? -4 : 2), q.big ? 76 : q.red === 2 ? 52 : 38, q.on ? BACK : INK, 'center', 600, q.w - 20); g.globalAlpha = 1;
      } else if (q.kind === 'switch') {
        g.fillStyle = hot ? '#24407a' : FIELD; g.beginPath(); g.roundRect(q.x, q.y, q.w, q.h, 20); g.fill(); if (hot) { g.lineWidth = 2.5; g.strokeStyle = ACCENT; g.stroke(); }
        this.text(q.label, q.x + 30, m + 2, 42, INK, 'left', 600, q.w - 190);
        const x = q.x + q.w - 140; g.fillStyle = q.on ? ACCENT : '#31466f'; g.beginPath(); g.roundRect(x, m - 29, 110, 58, 29); g.fill(); g.fillStyle = q.on ? BACK : INK; g.beginPath(); g.arc(x + (q.on ? 81 : 29), m, 21, 0, 7); g.fill();
      } else {
        this.text(q.label, q.x + 4, q.y + 28, 36, DIM, 'left', 500); if (q.note) this.text(q.note, q.x + q.w - 4, q.y + 28, 36, INK, 'right', 600); const a = q.x + 26, b = q.x + q.w - 26, y = q.y + 88, x = a + (b - a) * q.value;
        g.fillStyle = '#31466f'; g.beginPath(); g.roundRect(a, y - 6, b - a, 12, 6); g.fill(); g.fillStyle = ACCENT; g.beginPath(); g.roundRect(a, y - 6, x - a, 12, 6); g.fill(); if (q.middle) { g.fillStyle = '#5a719f'; g.fillRect((a + b) / 2 - 2, y - 17, 4, 34); } g.fillStyle = ACCENT; g.beginPath(); g.arc(x, y, hot ? 32 : 27, 0, 7); g.fill();
      }
    }
    this.texture.needsUpdate = true;
  }
  /** Punkt panelu (0..1) na element pod nim. */
  at(u, v) { const x = u * this.w, y = (1 - v) * this.h; return this.widgets.find(q => q.kind !== 'title' && q.kind !== 'text' && !q.off && x > q.x - 5 && x < q.x + q.w + 5 && y > q.y - 5 && y < q.y + q.h + 5) ?? null; }
  hover(q) { if (q?.x !== this.hot?.x || q?.y !== this.hot?.y) { this.hot = q; this.draw(); return !!q; } return false; }
  press(q, u) { if (!q) return; if (q.kind === 'slider') q.act(Math.min(1, Math.max(0, (u * this.w - q.x - 26) / (q.w - 52)))); else q.act(); this.draw(); }
}

/** Karta elementu: nazwa i liczby; zawsze zwrocona do patrzacego. */
export class Card extends Sheet {
  constructor() {
    super(760, 420, 0.28); this.mesh.visible = false; this.mesh.material.depthTest = false; this.mesh.renderOrder = 22;
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array(6), 3));
    this.line = new THREE.Line(g, new THREE.LineBasicMaterial({ color: 0xffd23f, depthTest: false, transparent: true, toneMapped: false })); this.line.frustumCulled = false; this.line.visible = false; this.line.renderOrder = 21;
  }
  show(info) {
    const key = JSON.stringify(info); if (key === this.key) return; this.key = key;
    const rows = info.rows ?? [], h = 116 + Math.max(rows.length, info.about && !rows.length ? 1 : 0) * 70 + 12; this.tall = h;
    this.card(h, 28); this.text(info.name, 36, 62, 50, ACCENT, 'left', 600, 690);
    rows.forEach(([a, b], k) => { const y = 142 + k * 70; this.text(a, 36, y, 38, DIM, 'left', 500, 400); this.text(b, 724, y, 42, INK, 'right', 600, 330); });
    if (!rows.length && info.about) this.text(info.about, 36, 142, 32, DIM, 'left', 500, 690);
    this.texture.needsUpdate = true;
  }
  /** Ustawia karte nad punktem `p`, na wprost `eye`. Staje nad cala makieta (`top`), zeby nie zaslaniac tego, co opisuje,
   *  ale nie dalej, niz widac bez zadzierania glowy. */
  place(p, eye, top = p.y, size = 1) {
    const d = new THREE.Vector3().subVectors(eye, p), far = d.length(), k = size * Math.min(1.6, Math.max(0.45, far / 0.95)); d.y = 0; d.normalize();
    const c = this.mesh.position.copy(p).addScaledVector(d, 0.10 * k); c.y += Math.max(0.15 * k, Math.min(top - p.y + 0.12 * k, 0.42 * far)); this.mesh.scale.setScalar(k); this.mesh.lookAt(eye);
    const a = this.line.geometry.attributes.position; a.setXYZ(0, p.x, p.y, p.z); a.setXYZ(1, c.x, c.y - (this.size[1] / 2 - (this.h - this.tall) / this.h * this.size[1]) * k + 0.002, c.z); a.needsUpdate = true;
    this.mesh.visible = this.line.visible = true;
  }
  hide() { this.mesh.visible = this.line.visible = false; this.key = ''; }
}
