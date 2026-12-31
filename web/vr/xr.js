// Gogle: wejscie do VR albo AR, chwytanie makiety jedna i dwiema rekami, promienie, dotyk panelu i noz przekroju.
import * as THREE from 'three';
import { Shader } from './tier.js';
import { pick, touch } from './pick.js';
import { Solid, TAU, paint } from './solid.js';

const V = () => new THREE.Vector3(), UP = new THREE.Vector3(0, 1, 0);
const TIPS = { index: 'index-finger-tip', thumb: 'thumb-tip' };

class Arm {
  constructor(xr, n) {
    const r = xr.renderer.xr;
    this.n = n; this.ray = r.getController(n); this.grip = r.getControllerGrip(n); this.hand = r.getHand(n);
    this.o = V(); this.d = V(); this.tip = V(); this.at = V(); this.q = new THREE.Quaternion(); this.held = null; this.live = false;
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute([0, 0, 0, 0, 0, -1], 3)); g.setAttribute('color', new THREE.Float32BufferAttribute([1, 0.82, 0.25, 0.9, 1, 0.82, 0.25, 0.15], 4));
    this.beam = new THREE.Line(g, new THREE.LineBasicMaterial({ vertexColors: true, transparent: true, toneMapped: false })); this.beam.frustumCulled = false; this.beam.renderOrder = 23;
    this.dot = new THREE.Mesh(new THREE.SphereGeometry(1, 12, 8), new THREE.MeshBasicMaterial({ color: 0xffd23f, toneMapped: false, depthTest: false, transparent: true })); this.dot.renderOrder = 24; this.dot.visible = false;
    this.ray.add(this.beam); xr.scene.add(this.ray, this.grip, this.hand, this.dot);
    this.body = new THREE.Mesh(xr.shape, xr.skin); this.grip.add(this.body);
    this.bones = new THREE.InstancedMesh(new THREE.SphereGeometry(1, 10, 8), xr.skin, 48); this.bones.frustumCulled = false; this.bones.visible = false; xr.scene.add(this.bones);
    this.ray.addEventListener('connected', e => { this.source = e.data; });
    this.ray.addEventListener('disconnected', () => { this.source = null; xr.release(this); });
    this.ray.addEventListener('selectstart', () => xr.press(this)); this.ray.addEventListener('selectend', () => xr.lift(this));
    this.ray.addEventListener('squeezestart', () => xr.grab(this)); this.ray.addEventListener('squeezeend', () => { if (this.held !== 'panel') xr.release(this); });
  }
  get bare() { return !!this.source?.hand; }
  joint(k) { const j = this.hand.joints?.[k]; return j?.visible ? j : null; }
  read() {
    this.live = !!this.source && this.ray.visible;
    this.body.visible = this.live && !this.bare; this.bones.visible = this.bare && !!this.joint(TIPS.index); this.beam.visible = this.live;
    if (!this.live) { this.dot.visible = false; return; }
    this.ray.updateWorldMatrix(true, false); this.o.setFromMatrixPosition(this.ray.matrixWorld); this.q.setFromRotationMatrix(this.ray.matrixWorld); this.d.set(0, 0, -1).applyQuaternion(this.q);
    const a = this.bare && this.joint(TIPS.index), b = this.bare && this.joint(TIPS.thumb);
    if (a) { this.tip.setFromMatrixPosition(a.matrixWorld); this.at.copy(this.tip); if (b) this.at.add(V().setFromMatrixPosition(b.matrixWorld)).multiplyScalar(0.5); }
    else { this.tip.copy(this.o).addScaledVector(this.d, 0.035); this.at.copy(this.o); if (this.grip.visible) { this.grip.updateWorldMatrix(true, false); this.at.setFromMatrixPosition(this.grip.matrixWorld); } }
    if (this.bones.visible) this._bones();
  }
  /** Dlon z kul: stawy i po dwie kulki miedzy nimi, zeby palce byly ciagle. */
  _bones() {
    const m = new THREE.Matrix4(), p = V(), q = V(); let n = 0, last = null;
    for (const [k, j] of Object.entries(this.hand.joints)) {
      if (!j.visible) continue; p.setFromMatrixPosition(j.matrixWorld); const r = (j.jointRadius ?? 0.008) * 0.92;
      this.bones.setMatrixAt(n++, m.makeScale(r, r, r).setPosition(p));
      if (last && !k.includes('metacarpal') && k !== 'wrist' && n < 48) { q.copy(p).add(last.p).multiplyScalar(0.5); const s = (r + last.r) / 2; this.bones.setMatrixAt(n++, m.makeScale(s, s, s).setPosition(q)); }
      last = { p: p.clone(), r };
    }
    this.bones.count = n; this.bones.instanceMatrix.needsUpdate = true;
  }
  buzz(k = 0.35, ms = 18) { this.source?.gamepad?.hapticActuators?.[0]?.pulse?.(k, ms); }
}

export class Xr {
  constructor(app) {
    this.app = app; this.renderer = app.renderer; this.scene = new THREE.Group(); app.scene.add(this.scene); this.mode = null;
    this.renderer.xr.enabled = true; this.renderer.xr.setReferenceSpaceType('local-floor'); this.renderer.xr.setFoveation(1);
    const s = new Solid(), f = paint(0xffffff);
    s.cyl([0, 0, -0.02], [0, -0.006, 0.055], 0.0155, f, { n: 18, r1: 0.013 }); s.ball([0, -0.006, 0.055], 0.013, f, { n: 14 }); s.ball([0, 0.003, -0.03], 0.024, f, { n: 20, k: [1, 0.68, 1.2] }); s.cyl([0.007, 0.016, -0.03], [0.007, 0.0215, -0.03], 0.0045, f, { n: 12 }); s.cyl([-0.007, 0.016, -0.036], [-0.007, 0.024, -0.036], 0.0055, f, { n: 12 });
    this.shape = s.geometry();
    this.skin = new Shader({ vertexShader: /* glsl */`
varying vec3 vN, vV; void main() { mat4 m = modelMatrix;
#ifdef USE_INSTANCING
  m = m * instanceMatrix;
#endif
  vec4 p = m * vec4(position, 1.); vN = mat3(m) * normal; vV = cameraPosition - p.xyz; gl_Position = projectionMatrix * viewMatrix * p; }`, fragmentShader: /* glsl */`
varying vec3 vN, vV; void main() { vec3 n = normalize(vN); float r = pow(1. - max(dot(n, normalize(vV)), 0.), 2.5); gl_FragColor = vec4(vec3(.16, .20, .28) * (.55 + .65 * max(n.y, 0.)) + vec3(.45, .55, .75) * r * .7, 1.);
#include <colorspace_fragment>
}` });
    this.arms = [0, 1].map(n => new Arm(this, n));
    this.base = null; this.want = null; this.clock = 0;
    this.ring = new THREE.Mesh(new THREE.RingGeometry(0.07, 0.085, 40).rotateX(-Math.PI / 2), new THREE.MeshBasicMaterial({ color: 0xffd23f, toneMapped: false, side: THREE.DoubleSide })); this.ring.visible = false; this.scene.add(this.ring);
    this.renderer.xr.addEventListener('sessionend', () => this._end());
  }
  static async modes() { const x = navigator.xr; if (!x) return {}; const ok = m => x.isSessionSupported(m).catch(() => false); return { vr: await ok('immersive-vr'), ar: await ok('immersive-ar') }; }

  async enter(mode) {
    const session = await navigator.xr.requestSession(mode === 'ar' ? 'immersive-ar' : 'immersive-vr', { requiredFeatures: ['local-floor'], optionalFeatures: ['hand-tracking', 'bounded-floor', ...(mode === 'ar' ? ['hit-test'] : [])] });
    this.mode = mode;
    this.renderer.xr.setFramebufferScaleFactor(+(new URLSearchParams(location.search).get('ostrosc') ?? 1.0));
    await this.renderer.xr.setSession(session);
    // Gracz staje krok przed stolem, ktory jest srodkiem sali.
    const r = this.renderer.xr.getReferenceSpace(); this.renderer.xr.setReferenceSpace(r.getOffsetReferenceSpace(new XRRigidTransform({ x: 0, y: 0, z: -this.app.stand() })));
    const rates = session.supportedFrameRates; if (rates?.length && session.updateTargetFrameRate && Math.max(...rates) <= 120 && /Quest|OculusBrowser/.test(navigator.userAgent)) session.updateTargetFrameRate(rates.includes(72) ? 72 : Math.min(...rates)).catch(() => {});
    this.app.entered(mode); this.home = false;
    if (mode === 'ar') this._seek(session);
  }
  async _seek(session) {
    // Prawdziwy stol wskazuje sie wzrokiem albo kontrolerem; bez tego makieta stoi po prostu przed graczem.
    this.app.placing = false;
    try { const space = await session.requestReferenceSpace('viewer'); this.eyes = await session.requestHitTestSource({ space }); this.app.placing = true; } catch { this.eyes = null; }
  }
  _end() { this.app.walk?.wyjdz(); this.mode = null; this.eyes = null; this.aimed = null; this.ring.visible = false; this.base = this.want = null; for (const a of this.arms) { a.held = null; a.dot.visible = a.bones.visible = false; } this.app.left(); }

  // ---- Wskazywanie --------------------------------------------------------------------------------------------
  _panel(a, p = this.app.panel) {
    const m = p.mesh; if (!m.visible) return null;
    const inv = m.matrixWorld.clone().invert(), o = a.o.clone().applyMatrix4(inv), d = a.d.clone().transformDirection(inv), t = -o.z / d.z, uv = q => [q.x / p.size[0] + 0.5, q.y / p.size[1] + 0.5];
    const tip = a.tip.clone().applyMatrix4(inv), n = uv(tip), k = m.scale.x, near = tip.z * k < 0.06 && tip.z * k > -0.05 && n[0] > -0.02 && n[0] < 1.02 && n[1] > -0.02 && n[1] < 1.02;
    if (near) return { near: true, uv: n, z: tip.z * k, t: a.o.distanceTo(a.tip) };
    if (!(t > 0) || o.z < 0) return null;
    const h = uv(o.addScaledVector(d, t)); return h[0] < 0 || h[0] > 1 || h[1] < 0 || h[1] > 1 ? null : { uv: h, t: t * k };
  }
  _model(a) {
    const root = this.app.plant.root, inv = root.matrixWorld.clone().invert(), o = a.o.clone().applyMatrix4(inv), d = a.d.clone().transformDirection(inv);
    const k = root.scale.x, hit = (this.app.touching && a.bare ? touch(this.app.list, a.tip.clone().applyMatrix4(inv).toArray()) : null) ?? pick(this.app.list, o.toArray(), d.toArray());
    return hit && { ...hit, far: hit.t * k };
  }
  _knob(a) { if (!this.app.knob.visible) return null; const p = this.app.knobAt(), r = Math.max(0.03, 0.05 * a.o.distanceTo(p)), t = V().subVectors(p, a.o).dot(a.d); return a.tip.distanceTo(p) < 0.055 || (t > 0 && V().copy(a.o).addScaledVector(a.d, t).distanceTo(p) < r) ? { t: Math.max(t, 0) } : null; }

  update(dt, frame) {
    if (!this.mode) return;
    this.clock += dt; const app = this.app, eye = V().setFromMatrixPosition(this.renderer.xr.getCamera().matrixWorld);
    if (!this.home && eye.y > 0.2) { this.home = true; app.summon(eye, null); }
    if (this.eyes && app.placing && frame) {
      const h = frame.getHitTestResults(this.eyes)[0], pose = h?.getPose(this.renderer.xr.getReferenceSpace());
      this.aimed = pose ? V().copy(pose.transform.position) : null; this.ring.visible = !!pose; if (pose) this.ring.position.copy(this.aimed);
    } else this.ring.visible = false;
    let touched = null;
    for (const a of this.arms) {
      a.read(); if (!a.live) continue;
      this._stick(a, dt);
      let far = 3, dot = false; a.over = null; a.knob = null; a.hit = null;
      const p = a.held && a.held !== 'panel' ? null : this._panel(a);
      // Tablet w grze sam wie, co na nim jest: dostaje tylko dotkniecie.
      if (app.panel.point) { if (p) { a.over = p; far = p.t; dot = !p.near; } if (a.held === 'panel' ? p && !p.near : p?.near) app.panel.point(a, p.uv, a.held === 'panel' || p.z < 0.006); else if (a.held !== 'panel') app.panel.point(a, null, false); }
      else if (p) {
        const q = app.panel.at(...p.uv); a.over = p; far = p.t; dot = !p.near;
        if (a.held === 'panel') { if (a.widget?.kind === 'slider') app.panel.press(a.widget, p.uv[0]); }
        else {
          touched ??= q ?? false; if (q && q !== a.was && (q.x !== a.was?.x || q.y !== a.was?.y)) a.buzz(0.15, 8); a.was = q;
          // Palec przechodzi przez panel: to jest nacisniecie. Suwak dziala, dopoki palec go dotyka.
          if (p.near) { const down = p.z < 0.006; if (down && (!a.down || q?.kind === 'slider')) { app.panel.press(q, p.uv[0]); if (!a.down) a.buzz(0.5, 24); } a.down = down; }
        }
      } else if (a.held === 'panel' && a.widget?.kind !== 'slider') a.held = a.held;
      if (!p) a.down = false;
      if (!p && !a.held) {
        a.knob = app.walk?.on ? null : this._knob(a); if (app.walk?.on) far = 4; if (a.knob) { far = a.knob.t; dot = true; }
        else if (!app.placing && !app.walk?.on) { a.hit = this._model(a); if (a.hit) { far = a.hit.far; dot = true; } }
      }
      if (a.held === 'knob') { const k = app.plant.root; app.setPlane(a.from + V().subVectors(a.at, a.start).applyAxisAngle(UP, -k.rotation.y).z / k.scale.x * (a.gain ?? 1)); }
      if (a.held === 'carry') { const m = new THREE.Matrix4().compose(a.at, a.q, new THREE.Vector3(1, 1, 1)).multiply(a.hold); m.decompose(app.panel.mesh.position, app.panel.mesh.quaternion, V()); app.panel.mesh.updateMatrixWorld(); }
      a.beam.scale.z = Math.max(0.01, a.held ? 0.08 : far); a.beam.visible = !(p?.near) && a.held !== 'grab';
      a.dot.visible = dot && !a.held; if (dot) { a.dot.position.copy(a.o).addScaledVector(a.d, far); a.dot.scale.setScalar(0.0035 + far * 0.0028); }
    }
    app.knobHot(this.arms.some(a => a.live && (a.knob || a.held === 'knob')));
    app.panel.hover(touched || null);
    if (!app.walk?.on) this._move(dt);
    const hover = this.arms.find(a => a.live && a.hit)?.hit; app.hover(hover ?? null);
    app.follow(eye, dt);
  }
  _stick(a, dt) {
    if (this.app.walk?.on) return this.app.walk.rece.galka(a, dt); const g = a.source.gamepad; if (!g || a.bare) return; const x = g.axes[2] ?? 0, y = g.axes[3] ?? 0, app = this.app, dead = v => Math.abs(v) < 0.2 ? 0 : v;
    // Lewa galka obraca i powieksza, a prawa obraca i zmienia wysokosc oczu: swiat opada, gdy gracz sie wznosi. W AR makieta stoi na prawdziwym stole.
    const wznosi = this.mode === 'vr' && a.source.handedness === 'right'; if (wznosi && dead(y) && Math.abs(y) > Math.abs(x)) { app.plant.root.position.y += dead(y) * dt * 0.9; this.want = null; this._baseline(); }
    if (dead(x) || dead(y) && !wznosi) { app.turn(-dead(x) * dt * 1.5, wznosi ? 1 : Math.exp(-dead(y) * dt * 1.1)); this.want = null; this._baseline(); }
    const b = [4, 5].map(k => !!g.buttons[k]?.pressed); if (b[0] && !a.b?.[0]) { app.summon(V().setFromMatrixPosition(this.renderer.xr.getCamera().matrixWorld), a); a.buzz(); } if (b[1] && !a.b?.[1]) { app.reset(); this._baseline(); a.buzz(); } a.b = b;
  }

  // ---- Chwyt ---------------------------------------------------------------------------------------------------
  press(a) {
    if (!a.live) return; const app = this.app;
    if (a.over && app.panel.point) { if (!a.over.near) { a.held = 'panel'; app.panel.point(a, a.over.uv, true); } return; }
    if (a.over) { const q = app.panel.at(...a.over.uv); if (q && !a.over.near) { app.panel.press(q, a.over.uv[0]); a.held = 'panel'; a.widget = q; a.buzz(0.5, 24); } return; }
    if (app.walk?.on) { app.walk.rece.spust(a); return; }
    if (app.placing && this.aimed) { app.put(this.aimed, V().setFromMatrixPosition(this.renderer.xr.getCamera().matrixWorld)); a.buzz(0.6, 40); return; }
    if (a.knob) { this._take(a); return; }
    if (a.bare) { a.t0 = this.clock; a.p0 = a.at.clone(); a.tap = a.hit; this._hold(a); return; }
    app.select(a.hit); a.buzz(a.hit ? 0.35 : 0.1);
  }
  lift(a) {
    if (this.app.walk?.on) this.app.walk.rece.pusc(a);
    const tap = a.bare && a.held === 'grab' && this.clock - a.t0 < 0.4 && a.p0.distanceTo(a.at) < 0.025; this.release(a); if (tap) this.app.select(a.tap);
  }
  grab(a) {
    if (!a.live) return;
    // Panel przenosi sie z bliska; z daleka chwyt nalezy do makiety, choc promien leci przez panel.
    if (a.over && (a.over.near || a.over.t < 0.24)) { a.held = 'carry'; const m = this.app.panel.mesh; m.updateMatrixWorld(); a.hold = new THREE.Matrix4().compose(a.at, a.q, new THREE.Vector3(1, 1, 1)).invert().multiply(m.matrixWorld); this.app.carried = true; a.buzz(); return; }
    if (this.app.walk?.on) return; if (a.knob) this._take(a); else this._hold(a);
  }
  _take(a) { a.held = 'knob'; a.start = a.at.clone(); a.from = this.app.plant.plane; a.gain = Math.max(1, a.knob.t / 0.35); a.buzz(); }
  _hold(a) { a.held = 'grab'; this._baseline(); a.buzz(0.4, 25); }
  release(a) { const was = a.held; a.held = null; a.widget = null; if (was === 'panel') this.app.panel.point?.(a, null, false); if (was === 'grab') this._baseline(); }
  _baseline() {
    const g = this.arms.filter(a => a.held === 'grab'), r = this.app.plant.root;
    this.base = g.length ? { g, p: r.position.clone(), yaw: r.rotation.y, k: r.scale.x, at: g.map(a => a.at.clone()), q: g.map(a => a.q.clone()) } : null;
  }
  _move(dt) {
    const b = this.base, app = this.app;
    if (b) {
      let c0, c1, yaw = 0, k = 1;
      if (b.g.length > 1) {
        const [u, v] = [V().subVectors(b.at[1], b.at[0]), V().subVectors(b.g[1].at, b.g[0].at)]; c0 = V().addVectors(b.at[0], b.at[1]).multiplyScalar(0.5); c1 = V().addVectors(b.g[0].at, b.g[1].at).multiplyScalar(0.5);
        k = Math.max(0.02, v.length()) / Math.max(0.02, u.length()); yaw = Math.atan2(u.z, u.x) - Math.atan2(v.z, v.x);
      } else {
        c0 = b.at[0]; c1 = b.g[0].at; const q = b.g[0].q.clone().multiply(b.q[0].clone().invert()); yaw = 2 * Math.atan2(q.y, q.w);
      }
      k = Math.min(app.limits()[1] / b.k, Math.max(app.limits()[0] / b.k, k)); yaw = Math.atan2(Math.sin(yaw), Math.cos(yaw));
      this.want = { p: V().subVectors(b.p, c0).applyAxisAngle(UP, yaw).multiplyScalar(k).add(c1), yaw: b.yaw + yaw, k: b.k * k };
    }
    if (this.want) {
      const r = app.plant.root, s = 1 - Math.exp(-dt * 24), w = this.want;
      r.position.lerp(w.p, s); r.scale.setScalar(r.scale.x + (w.k - r.scale.x) * s); r.rotation.y += Math.atan2(Math.sin(w.yaw - r.rotation.y), Math.cos(w.yaw - r.rotation.y)) * s; app.moved();
      if (!b && r.position.distanceTo(w.p) < 1e-4) this.want = null;
    }
  }
}
