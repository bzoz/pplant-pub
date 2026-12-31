// Kamera na ekranie: gotowe ujecia liczone z wymiarow elektrowni, przelot miedzy nimi i granice, ktorych nie przekracza.
import * as THREE from 'three';
import { OrbitControls } from './lib/OrbitControls.js';

const V = (...a) => new THREE.Vector3(...a), RAD = Math.PI / 180, clamp = (v, a, b) => Math.min(b, Math.max(a, v)), ease = t => t * t * (3 - 2 * t);
/** Ujecia w kolejnosci przyciskow: skad patrzy kamera (stopnie w bok od przodu i w gore), jak szeroko i z jakim zapasem miejsca. `tall` zmienia je na waskim ekranie, gdzie dluga elektrownia widziana od przodu bylaby paskiem, a `sea` i `space` pod woda i w kosmosie. */
const SHOTS = {
  whole: { name: 'Całość', side: -20, up: 15, fov: 32, room: 1.04, tall: { side: -44, up: 15, fov: 38 }, sea: { tall: { side: -58, up: 12, fov: 56 } } },
  drone: { name: 'Z drona', side: -42, up: 32, fov: 38, room: 1.08, fly: true, tall: { side: -56 }, sea: { name: 'Z góry', tall: { side: -66, fov: 58 } }, space: { name: 'Z góry' } },
  ground: { name: 'Z ziemi', side: -34, fov: 58, room: 0.92, most: 57, tall: { most: 80 }, sea: { name: 'Z dna', tall: { side: -52, fov: 74 } }, space: { name: 'Z boku', up: 2, room: 1.04 } },
  reactor: { name: 'Reaktor', side: -16, up: 10, fov: 34, room: 1.16, open: ['walls', 'containment', 'vessel'] },
  turbine: { name: 'Maszynownia', side: 18, up: 14, fov: 34, room: 1.1, open: ['walls', 'gear'] },
};
/** Kadr obslugi paliwa: gra podaje prostokat z rysunku, a kamera patrzy na niego z gory i lekko z boku. */
const HALL = { side: -14, up: 20, fov: 34, room: 1.02, open: ['walls', 'containment'] };
const PARTS = { reactor: ['vessel', 'pool', 'core', 'boiler', 'pressurizer', 'nozzle', 'reflector'], turbine: ['turbine', 'low_turbine', 'generator', 'condenser'] };
/** Ile sekund trwa odjazd po wybuchu. */
const LONG = 9;
const calm = matchMedia('(prefers-reduced-motion: reduce)');

export class Camera {
  constructor(app, canvas) {
    this.app = app; this.eye = app.camera; this.now = 'whole'; this.trip = this.pull = null;
    this.orbit = Object.assign(new OrbitControls(this.eye, canvas), { enableDamping: true, dampingFactor: 0.07, zoomToCursor: true, rotateSpeed: 0.7, autoRotateSpeed: 0.7 });
    // Ruch gracza przerywa przelot, odjazd i krazenie drona, a samo dotkniecie elementu nie.
    const stop = () => { this.trip = this.pull = null; this.orbit.autoRotate = false; if (this.now) { this.now = null; app._page(); } }; let from = null;
    canvas.addEventListener('pointerdown', e => { from = [e.clientX, e.clientY]; });
    canvas.addEventListener('pointermove', e => { if (from && (e.buttons || e.pointerType === 'touch') && Math.hypot(e.clientX - from[0], e.clientY - from[1]) > 6) { from = null; stop(); } });
    canvas.addEventListener('wheel', stop, { passive: true });
  }
  shots() { return Object.keys(SHOTS).filter(k => !PARTS[k] || this.parts(k).length).map(k => [k, this.shot(k).name]); }
  /** Ujecie dla tego miejsca i ksztaltu ekranu. */
  shot(k) { const s = { ...SHOTS[k], ...SHOTS[k][this.app.world.kind] }; return this.free && this.free[0] < this.free[1] * 0.8 ? { ...s, ...s.tall } : s; }
  parts(k) { return this.app.list?.filter(t => PARTS[k].includes(t.kind)) ?? []; }

  /** Prostopadloscian w ukladzie elektrowni: calosc albo wybrane urzadzenia. */
  box(l) {
    const b = new THREE.Box3(); for (const t of l) { b.expandByPoint(V(...t.lo)); b.expandByPoint(V(...t.hi)); }
    // Dziob i rufa okretu wystaja poza to, co jest na rysunku.
    const h = this.app.plant.c.M.hull; if (h && l === this.app.list) { b.min.x -= 0.75 * (h.y1 - h.y0); b.max.x += 0.75 * (h.y1 - h.y0); }
    b.min.y = Math.max(0, b.min.y); return b;
  }
  /** Uklad elektrowni w ukladzie sceny; metr na rysunku ma `unit` jednostek. */
  frame() { const r = this.app.plant.root; r.updateWorldMatrix(true, false); return { m: r.matrixWorld, k: r.scale.x, metre: r.scale.x * this.app.plant.layout.unit }; }
  /** Wolna czesc okna: bez panelu z boku albo u dolu. */
  resize({ w, h, free: [x, y, u, v] }) {
    this.free = [u / h, v / h]; this.tiny = u < v * 0.8 || h < 420;
    this.eye.aspect = w / h; this.eye.setViewOffset(w, h, (w - u) / 2 - x, (h - v) / 2 - y, w, h); this.eye.updateProjectionMatrix();
  }
  /** Najnizsze miejsce dla oka nad tym punktem, w jednostkach rysunku. */
  floor(x, z) { const U = this.app.plant.layout.unit; return this.app.world.floor(x / U, z / U) * U; }
  /** Najblizsze miejsce, z ktorego widac caly prostopadloscian `b`. Kierunek podaja katy, a z ziemi patrzy sie z wysokosci oczu. */
  stand(b, s) {
    const [fx, fy] = this.free, half = Math.tan(s.fov * RAD / 2) / (fx < fy ? Math.max(1, s.room) : s.room), mid = b.getCenter(V()), size = b.getSize(V()), a = s.side * RAD;
    let up = (s.up ?? 0) * RAD, d = 0;
    if (s.up === undefined) mid.y = b.min.y + size.y * 0.42;
    for (let n = 0; n < 6; n++) {
      const back = V(Math.sin(a) * Math.cos(up), Math.sin(up), Math.cos(a) * Math.cos(up)), right = V(Math.cos(a), 0, -Math.sin(a)), over = V().crossVectors(back, right); d = 0;
      for (let c = 0; c < 8; c++) { const p = V(c & 1 ? b.max.x : b.min.x, c & 2 ? b.max.y : b.min.y, c & 4 ? b.max.z : b.min.z).sub(mid); d = Math.max(d, p.dot(back) + Math.max(Math.abs(p.dot(right)) / (half * fx), Math.abs(p.dot(over)) / (half * fy))); }
      if (s.up !== undefined) break;
      up = Math.asin(clamp((this.floor(mid.x + d * Math.sin(a), mid.z + d * Math.cos(a)) - mid.y) / d, -0.9, 0.9));
    }
    return { mid, a, up, d, fov: s.fov };
  }
  /** To samo, ale z lekko innego kata, gdy przed sama kamera stalaby latarnia: przy malej elektrowni jest tego samego wzrostu co ona. */
  clear(b, s) {
    let best = null; const U = this.app.plant.layout.unit, [fx, fy] = this.free, tan = Math.tan(s.fov * RAD / 2), posts = this.app.world.kind === 'land' ? this.app.plant.c.site.posts : [];
    for (const rise of posts.length ? [0, 5, 10, 15] : [0]) for (const turn of posts.length ? [0, -5, 5, -10, 10] : [0]) {
      const q = this.stand(b, { ...s, side: s.side + turn, ...(rise && { up: s.up + rise }) }), back = V(Math.sin(q.a) * Math.cos(q.up), Math.sin(q.up), Math.cos(q.a) * Math.cos(q.up)), right = V(Math.cos(q.a), 0, -Math.sin(q.a)), over = V().crossVectors(back, right), eye = q.mid.clone().addScaledVector(back, q.d); let bad = (Math.abs(turn) + rise) / 60;
      for (const p of posts) for (const [y, w] of [[p[1], 1], [p[1] * 0.6, 0.3]]) { const o = V(p[0], y, p[2]).multiplyScalar(U).sub(eye), t = -o.dot(back); if (t > 0 && t < q.d && Math.abs(o.dot(right)) < t * tan * fx * 0.95 && Math.abs(o.dot(over)) < t * tan * fy * 0.95) bad += w * Math.min(1, (6 * U / t) ** 2); }
      if (!best || bad < best.bad - 1e-6) best = { ...q, bad };
    }
    return best;
  }
  /** Miejsce dla czlowieka przed elektrownia: najchetniej za brama, zeby plot nie zaslanial, z dala od drzew i latarni i tak, zeby wszystko zmiescilo sie w kadrze. */
  spot(b, s) {
    const { world, plant } = this.app, U = plant.layout.unit, S = plant.c.site, [fx, fy] = this.free, f = S.fence, box = b.clone(); box.min.divideScalar(U); box.max.divideScalar(U);
    const mid = box.getCenter(V()), T = world.wood.geometry.attributes.aTree.array, near = []; for (let i = 0; i < world.trees; i++) if (Math.hypot(T[4 * i], T[4 * i + 2]) < 260 && T[4 * i + 2] > box.min.z) near.push(i * 4);
    let best = null; const front = box.max.z + 14;
    for (let j = 0; j <= 16; j++) for (let i = 0; i <= 14; i++) {
      const z = front + (f[3] + 70 - front) * (j / 16) ** 1.5, x = mid.x - (0.15 + i / 14) * (mid.x - f[0] + (z > f[3] ? 40 : -2)); if (z < f[3] + 1.5 && (z > f[3] - 1.5 || x < f[0] + 1.5)) continue;
      const P = V(x, world.floor(x, z), z), go = Math.hypot(mid.x - x, mid.z - z); let lo = [9, 9], hi = [-9, -9]; const turn = Math.atan2(x - mid.x, z - mid.z);
      for (let c = 0; c < 8; c++) { const p = V(c & 1 ? box.max.x : box.min.x, c & 2 ? box.max.y : box.min.y, c & 4 ? box.max.z : box.min.z).sub(P), side = Math.atan2(-p.x, -p.z) - turn, q = [-Math.atan2(Math.sin(side), Math.cos(side)), Math.atan2(p.y, Math.hypot(p.x, p.z))]; for (const k of [0, 1]) { lo[k] = Math.min(lo[k], q[k]); hi[k] = Math.max(hi[k], q[k]); } }
      const yaw = turn - (lo[0] + hi[0]) / 2, tan = Math.max(Math.tan((hi[0] - lo[0]) / 2) / fx, Math.tan((hi[1] - lo[1]) / 2) / fy) / s.room, fov = 2 * Math.atan(tan) / RAD, dir = [-Math.sin(yaw), -Math.cos(yaw)];
      let bad = Math.max(0, fov - s.most) / 6 + Math.max(0, s.fov - fov) / 30 + Math.abs(yaw / RAD - s.side) / 60 + (z > f[3] ? 2 : 0);
      for (const o of near) { const u = T[o] - x, v = T[o + 2] - z, t = u * dir[0] + v * dir[1], l = Math.abs(u * dir[1] - v * dir[0]), h = T[o + 3], r = Math.hypot(u, v); if (r < 1.5 + h * 0.4) bad += 3; else if (t > 0 && t < go && l < t * tan * fx + h * 0.3) bad += Math.min(1, h * 0.6 / (t * tan * fx)) * clamp((T[o + 1] + h - P.y) / (t * tan * fy) + 0.1, 0, 1) * 1.5; }
      // Slup latarni przed sama elektrownia dzieli obraz na pol, a przy brzegu nie przeszkadza.
      for (const p of S.posts) { const u = p[0] - x, v = p[2] - z, t = u * dir[0] + v * dir[1], q = Math.abs(u * dir[1] - v * dir[0]) / Math.max(0.1, t * tan * fx); if (Math.hypot(u, v) < 6) bad += 0.6; if (t > 0 && t < go && q < 0.75) bad += 0.45 * Math.min(1, 14 / t); }
      if (!best || bad < best.bad) best = { bad, P, yaw, up: (lo[1] + hi[1]) / 2, fov: Math.max(fov, 30), go };
    }
    const { P, yaw, up, go, fov } = best; return { mid: V(P.x - Math.sin(yaw) * go, P.y + Math.tan(up) * go, P.z - Math.cos(yaw) * go).multiplyScalar(U), a: yaw, up: -up, d: go / Math.cos(up) * U, fov };
  }
  /** Przelot do ujecia; `at` to pojedynczy element zamiast nazwy ujecia. */
  go(k, now = false, at = null, shut = false) {
    if (!this.app.plant.layout || this.app.xr.mode) return;
    if (k === 'hall' && !this.rect) k = 'whole';
    const s = at ? { side: -14, up: 12, fov: 34, room: 1.0 } : k === 'hall' ? HALL : this.shot(k), l = at ? [at] : k === 'hall' ? [this.rect] : PARTS[k] ? this.parts(k) : this.app.list; if (!l.length) return this.go('whole', now);
    const b = this.box(l); if (at) b.expandByScalar(Math.max(20, b.getSize(V()).length() * 0.3));
    if (s.open && !now && !shut) for (const c of s.open) this.app.plant.on[c] = true;
    const { m, k: scale } = this.frame(), q = k === 'ground' && this.app.world.kind === 'land' ? this.spot(b, s) : this.clear(b, s), to = { t: q.mid.applyMatrix4(m), a: q.a, up: q.up, d: q.d * scale, fov: q.fov };
    this.now = at ? null : k; this.orbit.autoRotate = false;
    // Ujecie wybrane w czasie wybuchu tez odjezdza, od nowa; po zmianie okna odjazd trwa dalej.
    if (this.pull) this.pull = now ? { t: this.pull.t } : at || this.pull.t >= LONG ? null : { t: 0 };
    if (now || calm.matches) { this.trip = null; this._set(to); this.orbit.autoRotate = !!s.fly && !calm.matches; }
    else this._fly(to, !!s.fly);
    this.app._page();
  }
  /** Gra pokazuje obsluge paliwa: `rect` to [x0, y0, x1, y1] na rysunku, a bez niego kamera wraca do calosci. Bez `press` kadr idzie za hakiem tylko dopoki gracz sam nie ruszyl kamery. */
  frameHall(press, rect) {
    if (!rect) { if (this.now === 'hall') this.go('whole'); return; }
    const { M } = this.app.plant.c, [x0, y0, x1, y1] = rect; this.rect = { lo: [x0 - M.shift, M.floor - y1, -70], hi: [x1 - M.shift, M.floor - y0, 70] };
    // Gdy to tylko dalszy ciag, przekroje zostaja takie, jakie ustawil gracz.
    if (press || this.now === 'hall') this.go('hall', false, null, !press);
  }
  _here() { const o = V().subVectors(this.eye.position, this.orbit.target), d = o.length(); return { t: this.orbit.target.clone(), a: Math.atan2(o.x, o.z), up: Math.asin(o.y / d), d, fov: this.eye.fov }; }
  /** Oko i cel w ukladzie elektrowni, do odtworzenia w drugim wygladzie. */
  save() { const inv = this.frame().m.clone().invert(), at = v => v.clone().applyMatrix4(inv).toArray(), T = this.trip; return { shot: this.now, fly: this.orbit.autoRotate || !!T?.fly, fov: this.eye.fov, eye: at(this.eye.position), target: at(this.orbit.target) }; }
  load({ shot, fly, fov, eye, target }) {
    this.trip = this.pull = null; this.now = shot; if (shot && !fly) return this.go(shot, true); const { m } = this.frame();
    this.orbit.target.fromArray(target).applyMatrix4(m); this.eye.position.fromArray(eye).applyMatrix4(m); this.eye.fov = fov; this.eye.updateProjectionMatrix(); this.orbit.autoRotate = fly && !calm.matches;
  }
  _fly(to, fly) { const from = this._here(); from.a = to.a + Math.atan2(Math.sin(from.a - to.a), Math.cos(from.a - to.a)); this.trip = { from, to, t: 0, fly }; this.orbit.autoRotate = false; }
  /** Po wybuchu kamera powoli odjezdza i patrzy wyzej, zeby bylo widac slup dymu, z kazdego ujecia tak samo. Na telefonie ruina bylaby wtedy plamka, wiec kamera podlatuje do niej z gory. */
  recede() {
    const l = this.parts('reactor'); if (!l.length || !this.tiny || this.app.world.kind !== 'land' || !this.app.plant.layout) { this.pull = { t: 0 }; return; }
    const from = this._here(), { m, k } = this.frame(), q = this.clear(this.box(l), { side: -30, up: 24, fov: 38, room: 1.25 });
    this._fly({ t: q.mid.applyMatrix4(m), a: q.a, up: q.up, d: q.d * k, fov: q.fov }, false); this.trip.long = 4; this.pull = { t: LONG, d: from.d, from }; this.now = null; this.app._page();
  }
  /** Wraca tam, skad odjechala. */
  back() { const q = this.pull; this.pull = null; if (!q?.d || this.app.xr.mode) return; const to = q.from ?? { ...this._here(), d: q.d, up: q.up, fov: q.fov }; if (!q.from) to.t.y = q.y; this._fly(to, this.orbit.autoRotate); }
  _recede(dt) {
    const q = this.pull, o = this.orbit; if (!q || this.trip || q.d && q.t >= LONG) return;
    if (!q.d) Object.assign(q, { ...this._here(), y: o.target.y, most: this._way(), eye: this.eye.position.clone(), t: q.t }); q.t = Math.min(LONG, q.t + dt);
    // Najszybciej w pierwszych sekundach, zeby kula ognia z drugiego wybuchu zmiescila sie w kadrze.
    const k = ease((q.t / LONG) ** 0.6), dir = V().subVectors(this.eye.position, o.target).normalize(), far = 1 + (q.most === Infinity ? 1.1 : 0.62) * k, go = Math.min(far, q.most); o.target.y = q.y + q.d * 0.2 * k;
    if (q.most === Infinity) this.eye.position.copy(o.target).addScaledVector(dir, q.d * go);
    else { // Z ziemi odchodzi sie po ziemi, a w gore tylko patrzy.
      dir.y = 0; this.eye.position.copy(q.eye).addScaledVector(dir.normalize(), q.d * (go - 1)); this.eye.fov = 2 * Math.atan(Math.tan(q.fov * RAD / 2) * far / go) / RAD; this.eye.updateProjectionMatrix();
    }
  }
  /** Ile razy dalej mozna odejsc po ziemi, zanim za plecami bedzie plot albo drzewo. Reszte odjazdu zastepuje wtedy szerszy kadr. */
  _way() {
    const { world, plant } = this.app; if (this.now !== 'ground' || world.kind !== 'land') return Infinity;
    const { m, metre } = this.frame(), at = p => { const q = p.clone().sub(V().applyMatrix4(m)).divideScalar(metre); return [q.x, q.z]; }, [x, z] = at(this.eye.position), [tx, tz] = at(this.orbit.target), d = Math.hypot(x - tx, z - tz), dx = (x - tx) / d, dz = (z - tz) / d, f = plant.c.site.fence; let way = Infinity;
    if (x > f[0] && x < f[2] && z > f[1] && z < f[3]) way = Math.min((dx < 0 ? f[0] - x : f[2] - x) / dx, (dz < 0 ? f[1] - z : f[3] - z) / dz) - 1.5;
    const T = world.wood.geometry.attributes.aTree.array; for (let i = 0; i < world.trees; i++) { const u = T[4 * i] - x, v = T[4 * i + 2] - z, t = u * dx + v * dz, r = 1.5 + T[4 * i + 3] * 0.4; if (t > 0 && t < d && Math.abs(u * dz - v * dx) < r) way = Math.min(way, t - r); }
    return 1 + Math.max(0, Math.min(way, 9 * d)) / d;
  }
  _set({ t, a, up, d, fov }) {
    this.orbit.target.copy(t); this.eye.position.set(t.x + d * Math.sin(a) * Math.cos(up), t.y + d * Math.sin(up), t.z + d * Math.cos(a) * Math.cos(up));
    if (this.eye.fov !== fov) { this.eye.fov = fov; this.eye.updateProjectionMatrix(); }
  }
  tick(dt) {
    const T = this.trip, o = this.orbit, { m, metre } = this.frame();
    if (T) {
      T.t = Math.min(1, T.t + dt / (T.long ?? 1.3)); const e = ease(T.t), mix = (x, y) => x + (y - x) * e, { from: a, to: b } = T;
      this._set({ t: a.t.clone().lerp(b.t, e), a: mix(a.a, b.a), up: mix(a.up, b.up), d: Math.exp(mix(Math.log(a.d), Math.log(b.d))), fov: mix(a.fov, b.fov) }); if (T.t >= 1) { this.trip = null; o.autoRotate = T.fly; }
    }
    this._recede(dt);
    // Kamera zostaje nad ziemia, a pod woda nad dnem, i w okolicy elektrowni; najblizej podchodzi na dwa metry.
    const { world, plant } = this.app, size = plant.size.length() * plant.root.scale.x, zero = V().applyMatrix4(m), low = zero.y + metre * (world.kind === 'land' ? 0 : world.floor(0, 0)), eye = this.eye.position;
    o.minDistance = 2 * metre; o.maxDistance = Math.max(12 * size, 300 * metre); o.maxTargetRadius = 1.5 * size; o.cursor.copy(zero);
    o.target.y = Math.max(o.target.y, low); o.maxPolarAngle = Math.acos(clamp((low + 1.6 * metre - o.target.y) / Math.max(1e-6, eye.distanceTo(o.target)), -1, 1)); o.update(dt);
    const floor = zero.y + metre * world.floor((eye.x - zero.x) / metre, (eye.z - zero.z) / metre); if (eye.y < floor) eye.y = floor;
    // Zasieg rysowania: od czubka nosa po horyzont, a tuz nad ziemia od polowy metra, zeby nie ucinalo trawy pod nogami.
    const near = Math.min(clamp(eye.distanceTo(o.target) * 0.012, 0.05 * metre, 5 * metre), (eye.y - floor + 1.6 * metre) * 0.35), far = Math.max(30, 14000 * metre);
    if (Math.abs(near / this.eye.near - 1) > 0.05 || Math.abs(far / this.eye.far - 1) > 0.05) { this.eye.near = near; this.eye.far = far; this.eye.updateProjectionMatrix(); }
  }
}
