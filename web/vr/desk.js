// Tablet w goglach: plotno samej gry, wiec sa na nim te same przyciski, lekcje, komunikaty i SCRAM co na telefonie. Promien albo palec dziala na nim jak dotyk.
import * as THREE from 'three';

/** Tyle pikseli ma wtedy plotno gry: patrz `DESK` w src/bridge.rs. */
const SIZE = [1080, 1440], WIDE = 0.42, [NONE, DOWN, MOVE, UP] = [0, 1, 2, 3];

export class Desk {
  constructor(app) {
    this.app = app; this.size = [WIDE, WIDE * SIZE[1] / SIZE[0]]; this.queue = []; this.at = [0, 0]; this.arm = null; this.sheet = null;
    this.mesh = new THREE.Group(); this.mesh.visible = false;
    this.face = new THREE.Mesh(new THREE.PlaneGeometry(...this.size), new THREE.MeshBasicMaterial({ color: 0x0b1730, toneMapped: false })); this.face.renderOrder = 20;
    const [w, h] = this.size, rim = 0.012, s = new THREE.Shape(), r = 0.02, x = w / 2 + rim, y = h / 2 + rim; s.moveTo(-x + r, -y); s.lineTo(x - r, -y); s.absarc(x - r, -y + r, r, -Math.PI / 2, 0); s.lineTo(x, y - r); s.absarc(x - r, y - r, r, 0, Math.PI / 2); s.lineTo(-x + r, y); s.absarc(-x + r, y - r, r, Math.PI / 2, Math.PI); s.lineTo(-x, -y + r); s.absarc(-x + r, -y + r, r, Math.PI, Math.PI * 1.5);
    this.back = new THREE.Mesh(new THREE.ExtrudeGeometry(s, { depth: 0.008, bevelEnabled: false }), new THREE.MeshBasicMaterial({ color: 0x1b2742, toneMapped: false })); this.back.position.z = -0.0095; this.mesh.add(this.back, this.face);
  }
  /** Jedna klatka gry i jej obraz: musi trafic na karte, zanim przegladarka pokaze plotno. */
  beat() {
    const q = this.queue.shift() ?? [NONE, ...this.at]; this.app.post.game.pulse(q[1], q[2], q[0]); if (!this.app.ready) return;
    const c = document.getElementById('obraz') ?? document.querySelector('canvas'), t = this.sheet;
    if (!t || t.image !== c || t.wide !== c.width || t.high !== c.height) { t?.dispose(); const n = this.sheet = new THREE.CanvasTexture(c); n.colorSpace = THREE.SRGBColorSpace; n.generateMipmaps = false; n.minFilter = THREE.LinearFilter; n.wide = c.width; n.high = c.height; this.face.material.map = n; this.face.material.color.set(0xffffff); this.face.material.needsUpdate = true; }
    this.sheet.needsUpdate = true;
  }
  rest() { this.queue.length = 0; this.arm = null; this.sheet?.dispose(); this.sheet = null; this.face.material.map = null; this.face.material.color.set(0x0b1730); this.face.material.needsUpdate = true; }
  /** Reka `a` dotyka tabletu (`on`) w miejscu `uv` albo go puszcza. Jedna naraz. */
  point(a, uv, on) {
    if (on && uv) this.at = [Math.min(1, Math.max(0, uv[0])) * SIZE[0], (1 - Math.min(1, Math.max(0, uv[1]))) * SIZE[1]];
    if (on && !this.arm) { this.arm = a; this.queue.push([DOWN, ...this.at]); a.buzz(0.4, 20); }
    else if (on && this.arm === a) { const l = this.queue.at(-1), q = [MOVE, ...this.at]; if (l?.[0] === MOVE) this.queue[this.queue.length - 1] = q; else this.queue.push(q); }
    else if (!on && this.arm === a) { this.arm = null; this.queue.push([UP, ...this.at]); }
  }
  // Reszta tego, czego `Xr` chce od panelu, ktory sam rysuje swoje przyciski.
  hover() {}
  draw() {}
}
