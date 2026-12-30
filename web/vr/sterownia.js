// Sterownia (nastawnia blokowa) do chodzenia, w skali 1:1. Jedno pomieszczenie dla elektrowni, w ktorej stoi gracz.
//
//   const s = await sterownia({ THREE, kind, order, quality, sound });
//   scena.add(s.group);              // podloga y = 0, srodek drzwi w poczatku ukladu, sala ciagnie sie w strone -z
//   s.update(app.plant, dt);         // stan: `Plant` (S, layout, model), `Stage` (ma `plant`) albo sama tablica stanu
//   s.view(kamera);                  // nieobowiazkowe, przed rysowaniem: przyrzady za plecami znikaja, a dalekie sa prostsze
//   const a = s.pick(raycaster);     // {id, value, label, act()} albo null; przy okazji podswietla to, na co wskazuje promien
//   a?.act();                        // wykonuje polecenie; `s.touch(punkt)` robi to samo dla palca w goglach
//
// `kind` to `layout.fuel`. `order` to obiekt z metodami panelu (scram, setPower, again, fault, setPace) albo funkcja, ktora dostaje akcje.
// Polecenia: scram, power (0..1 jak suwak panelu), fault (klucz awarii), pace, again, a z samej sali: cover, mute, accept, test.
import { tr, isEnglish } from './words.js';
import { letters } from './sterownia/pismo.js';
import { Paints } from './sterownia/farba.js';
import { Hall } from './sterownia/przyrzady.js';
import { Place, RAD } from './sterownia/bryla.js';
import { Reader, Past, Watch, normal, clamp } from './sterownia/sygnaly.js';
import { PACES } from './sterownia/pulpit.js';

const ROOMS = { rbmk: 'rbmk', pwr: 'zachodnia', bwr: 'zachodnia', heavy: 'nowa', pebble: 'nowa', pool: 'mala', test: 'mala', sub: 'okret', rocket: 'okret' };
const here = p => new URL(`./sterownia/${p}`, import.meta.url), PAGE = [512, 384];
/** Czy ta elektrownia ma sterownie do obejrzenia. */
export const hasRoom = kind => kind in ROOMS;

async function image(name) { const r = await fetch(here(name)); if (!r.ok) throw new Error(`${name}: ${r.status}`); return createImageBitmap(await r.blob(), { colorSpaceConversion: 'none', premultiplyAlpha: 'none' }); }
const pixels = (b, x, y, w, h, W = w, H = h) => { const c = new OffscreenCanvas(W, H), g = c.getContext('2d', { willReadFrequently: true }); g.drawImage(b, x, y, w, h, 0, 0, W, H); return g.getImageData(0, 0, W, H).data; };

export async function sterownia({ THREE, kind, order, quality, sound, bake }) {
  const name = ROOMS[kind]; if (!name) throw new Error(`brak sterowni dla ${kind}`); const lite = quality === 'lite' || quality === 'low' || !!quality?.light, loose = [];
  const [code, sheet, skin, lights] = await Promise.all([import(`./sterownia/${name === 'okret' ? 'mala' : name}.js`), letters(), image('faktury.webp'), bake ? null : fetch(here(`${name}.json`)).then(r => r.ok ? r.json() : null).catch(() => null)]);
  const room = code.variant?.(name) ?? code, paints = new Paints(THREE, lite), u = paints.u, H = new Hall(THREE, paints, sheet, tr), watch = new Watch(kind, H.sig), past = {}; H.faults = []; const { colliders } = room.build(H, watch, kind), sig = H.sig, reader = new Reader();
  H.finish(bake ?? lights?.size ?? 2048); const baked = lights?.stamp === H.stamp; if (lights && !baked) console.warn(`sterownia: swiatlo policzone dla ${lights.stamp}, a sala to ${H.stamp}`);
  // ---- Obrazki -------------------------------------------------------------------------------------------------
  { const n = Math.round(skin.height / skin.width), s = lite ? 256 : skin.width, a = new Uint8Array(s * s * 4 * n); for (let k = 0; k < n; k++) a.set(pixels(skin, 0, k * skin.width, skin.width, skin.width, s, s), 4 * s * s * k); const t = u.uSkin.value = new THREE.DataArrayTexture(a, s, s, n); t.format = THREE.RGBAFormat; t.wrapS = t.wrapT = THREE.RepeatWrapping; t.magFilter = THREE.LinearFilter; t.minFilter = THREE.LinearMipmapLinearFilter; t.generateMipmaps = true; t.anisotropy = lite ? 2 : 8; t.needsUpdate = true; loose.push(t); }
  if (baked) {
    const flat = async f => { const t = new THREE.Texture(await image(f)); t.flipY = false; t.generateMipmaps = false; t.minFilter = t.magFilter = THREE.LinearFilter; t.colorSpace = THREE.NoColorSpace; t.needsUpdate = true; loose.push(t); return t; };
    const cube = async f => { const b = await image(f), s = b.height, d = Array.from({ length: 6 }, (_, k) => { const t = new THREE.DataTexture(new Uint8Array(pixels(b, k * s, 0, s, s).buffer), s, s); t.needsUpdate = true; return t; }), t = new THREE.CubeTexture(d); t.generateMipmaps = true; t.minFilter = THREE.LinearMipmapLinearFilter; t.magFilter = THREE.LinearFilter; t.needsUpdate = true; loose.push(t); return t; };
    [u.uLm.value, u.uLs.value] = await Promise.all([flat(`${name}-swiatlo.webp`), flat(`${name}-awaria.webp`)]); if (!lite) [u.uEnvA.value, u.uEnvB.value] = await Promise.all([cube(`${name}-odbicie.webp`), cube(`${name}-odbicie-awaria.webp`)]);
  }
  u.uBoxA.value.fromArray(room.BOX[0]); u.uBoxB.value.fromArray(room.BOX[1]); u.uEye.value.fromArray(room.EYE);
  { const t = u.uDial.value = room.dial ? dial(THREE, room.dial) : paints.blank; loose.push(t); }
  if (H.card) { const { place, r, x, y } = H.card, f = H.card.face, g = new THREE.BufferGeometry(), c = [[-r, -r], [r, -r], [r, r], [-r, r]]; g.setAttribute('position', new THREE.Float32BufferAttribute(c.flatMap(q => place.at(q[0], q[1])), 3)); g.setAttribute('uv', new THREE.Float32BufferAttribute([0, 0, 1, 0, 1, 1, 0, 1], 2)); g.setAttribute('aLight', new THREE.Float32BufferAttribute(c.flatMap(q => f.light(x + q[0], y + q[1])), 2)); g.setIndex([0, 1, 2, 0, 2, 3]); const t = new THREE.DataTexture(room.cells(), room.CELLS, room.CELLS); t.needsUpdate = true; loose.push(t); H.add('mapa', new THREE.Mesh(g, H.card.mat = paints.card(t, [sig.id('col.0'), 24, room.CELLS, 1]))); }
  // Ekrany: jedna tablica obrazow, a zmienia sie tylko ta warstwa, na ktorej cos sie zmienilo.
  const pages = typeof room.pages === 'function' ? room.pages(kind) : room.pages ?? [], wide = room.PAGE ?? PAGE, [PW, PH] = lite && wide[0] > 600 ? wide.map(k => k * 0.75) : wide; let film = null, pen = null, turn = 0; const shown = [];
  if (pages.length) { film = new THREE.DataArrayTexture(new Uint8Array(PW * PH * 4 * pages.length), PW, PH, pages.length); film.minFilter = THREE.LinearMipmapLinearFilter; film.magFilter = THREE.LinearFilter; film.generateMipmaps = true; film.anisotropy = lite ? 1 : 8; film.colorSpace = THREE.NoColorSpace; film.needsUpdate = true; loose.push(film); pen = new OffscreenCanvas(PW, PH).getContext('2d', { willReadFrequently: true }); H.add('ekrany', new THREE.Mesh(H.pageGeometry, paints.screen(film, room.TUBE))); }
  const tape = H.past = new Past(THREE, H.tapes); u.uPast.value = tape.map; loose.push(tape.map, u.uSheet.value, paints.sigMap);
  // ---- Ramka i dymek -------------------------------------------------------------------------------------------
  const halo = H.add('ramka', new THREE.Mesh(new THREE.PlaneGeometry(1, 1), paints.halo()), 20), note = note_(THREE, paints), eye = new THREE.Vector3(), M = new THREE.Matrix4(), at = new THREE.Vector3(), X = new THREE.Vector3(), Y = new THREE.Vector3(), Z = new THREE.Vector3(), P = new THREE.Matrix4(), sight = new THREE.Frustum(), ball = new THREE.Sphere(); let seeing = false, kept = null, keep = 0, showing = 0, shown_ = 0; H.group.add(note.mesh); halo.visible = false; let over = null, seen = 0, clock = 0, late = null, cover = 0, coverTo = 0, lastRated = 0, lit = 1, spare = 0, gain = 1, first = true, english = isEnglish(), faultKey = '';
  /** Dymek i ramka siedza przy przyrzadzie, a dymek patrzy na widza i rosnie z odlegloscia, zeby dalo sie go przeczytac. */
  note.mesh.onBeforeRender = (r, s, cam) => { if (!over) return; const e = Z.setFromMatrixPosition(cam.matrixWorld); at.fromArray(over.place.at(0, over.h / 2, over.d + 0.02)).applyMatrix4(H.group.matrixWorld); const far = at.distanceTo(e), k = clamp(far * 0.30, 0.16, 1.3); Z.sub(at).normalize(); X.set(0, 1, 0).cross(Z).normalize(); Y.copy(Z).cross(X); at.addScaledVector(Y, k * note.tall / 2 + 0.01).addScaledVector(Z, Math.min(0.10, far * 0.12)); note.mesh.matrixWorld.makeBasis(X.multiplyScalar(k), Y.multiplyScalar(k * note.tall), Z).setPosition(at); };

  const app = () => order ?? globalThis.diorama?.app, speaker = () => sound ?? order?.sound ?? globalThis.diorama?.app?.sound, press = key => { if (key) { const i = sig.names.get(key); if (i !== undefined) { sig.v[i] = 1; pressed.set(key, 0.16); } } }, pressed = new Map();
  /** Polecenia: te, ktore zmieniaja symulacje, ida do `order`, a okienka i brzeczyk obsluguje sala. */
  const send = (id, value, action) => { const o = app(); if (typeof o === 'function') return o(action); if (!o) return; if (id === 'scram') o.scram?.(); else if (id === 'power') o.setPower?.(value); else if (id === 'again') o.again?.(); else if (id === 'fault') o.fault?.(value); else if (id === 'pace') o.setPace?.(value); };
  const action = q => {
    const a = q.act; if (!a) return null; let { id, value } = a; if (q.live && !q.live()) return null; const label = typeof q.name === 'function' ? q.name() : tr(q.name);
    if (id === 'scram' && q.cover && coverTo < 0.5) id = 'cover'; if (id === 'fault') { value = H.faults[a.slot]?.key; if (!value) return null; } if (id === 'power') { const now = reader.v.target ?? 100; value = clamp((clamp(now + a.by, 5, 100) / 100 - 0.05) / 0.95, 0, 1); }
    const out = { id, value, label, act() { press(q.press); chirp(speaker()); if (id === 'cover') coverTo = 1; else if (id === 'mute') watch.hush(); else if (id === 'accept') watch.accept(); else if (id === 'test') watch.test = 3; else { if (id === 'power') reader.v.target = 100 * (0.05 + 0.95 * value); send(id, value, out); } } }; return out;
  };
  // Obwodki na wszystkim, co cos robi: powstaja przy pierwszym pokazaniu, bo lista awarii zalezy od elektrowni.
  const works = H.add('dziala', new THREE.Mesh(new THREE.InstancedBufferGeometry(), paints.works()), 19); works.visible = false;
  const mark = () => { const l = H.hits.filter(q => q.act && !q.wall && (!q.live || q.live())), g = H._instances(new THREE.PlaneGeometry(1, 1), l.length), put = (k, n, f) => { const a = new Float32Array(n * l.length); l.forEach((q, i) => a.set(f(q), n * i)); g.setAttribute(k, new THREE.InstancedBufferAttribute(a, n)); }; put('iAt', 3, q => q.place.move(0, 0, Math.min(q.d, 0.014) + 0.001).o); put('iTurn', 4, q => q.place.quat()); put('iSize', 2, q => q.ring ?? [q.w, q.h]); works.geometry.dispose(); works.geometry = g; };
  // Promien i palec: przyrzady sa pudelkami na plytach, a pulpity zaslaniaja to, co za nimi.
  const inv = new THREE.Matrix4(), O = new THREE.Vector3(), D = new THREE.Vector3(), boxes = H.hits.map(q => ({ q, p: q.place, r: Math.hypot(q.w / 2 + 0.01, q.h / 2 + 0.01, q.d + 0.03) ** 2 })), into = (p, v) => p.into([v.x, v.y, v.z]);
  const strike = (p, w, h, d, near) => { const o = into(p, O), r = [0, 1, 2].map(k => { const a = [p.x, p.y, p.z][k]; return a[0] * D.x + a[1] * D.y + a[2] * D.z; }); let t0 = 0, t1 = near; for (const [k, a, b] of [[0, -w / 2, w / 2], [1, -h / 2, h / 2], [2, -0.004, d]]) { if (Math.abs(r[k]) < 1e-9) { if (o[k] < a || o[k] > b) return Infinity; continue; } let s = (a - o[k]) / r[k], e = (b - o[k]) / r[k]; if (s > e) [s, e] = [e, s]; t0 = Math.max(t0, s); t1 = Math.min(t1, e); if (t0 > t1) return Infinity; } return t0; };
  const aim = q => { over = q; seen = 0.35; }; let reachOf = 0;
  let dim = 1, shiver = 0;
  const api = {
    /** Wybuch w elektrowni: ile lamp swieci (0..1) i jak mocno trzesie sie sala. */
    shock(k, a) { dim = k; shiver = a; },
    /** Przez `s` sekund widac obwodki na przyrzadach, ktore naprawde dzialaja. */
    show(s) { mark(); showing = s; },
    /** Przyrzad na koncu promienia, takze nieczynny i daleki: {q, dal, pos, n}. `pos` i `n` (przod plyty) sa w ukladzie sali. */
    find(raycaster) { const a = over, b = seen, act = api.pick(raycaster), q = over; over = a; seen = b; return q ? { q, act, dal: reachOf, pos: q.place.o, n: q.place.z } : null; },
    /** Dymek przy tym przyrzadzie zostaje na `s` sekund. */
    tell(q, s) { kept = q; keep = s; },
    hits: H.hits,
    group: H.group, spawn: { pos: new THREE.Vector3(...room.SPAWN), yaw: 0 }, door: { pos: new THREE.Vector3(0, 0, 0), yaw: 0, width: room.DOOR.width, height: room.DOOR.height }, colliders: [...colliders, ...H.solid].map(b => new THREE.Box3(new THREE.Vector3(b[0], b[1], b[2]), new THREE.Vector3(b[3], b[4], b[5]))),
    pick(raycaster) {
      H.group.updateWorldMatrix(true, false); inv.copy(H.group.matrixWorld).invert(); O.copy(raycaster.ray.origin).applyMatrix4(inv); D.copy(raycaster.ray.direction).transformDirection(inv); let near = Math.min(raycaster.far ?? Infinity, 14), best = null;
      for (const { q, p } of boxes) { const t = strike(p, q.w, q.h, q.d, near); if (t < near) { near = t; best = q; } } if (!best || best.wall) { over = null; return null; } reachOf = near; aim(best); return action(best);
    },
    /** Palec w goglach: przyrzad, ktorego dotyka punkt, albo null. */
    touch(point) { H.group.updateWorldMatrix(true, false); inv.copy(H.group.matrixWorld).invert(); O.copy(point).applyMatrix4(inv); let near = 0.025, best = null; for (const { q, p, r } of boxes) { if (q.wall || !q.act || (O.x - p.o[0]) ** 2 + (O.y - p.o[1]) ** 2 + (O.z - p.o[2]) ** 2 > r) continue; const [x, y, z] = into(p, O); if (Math.abs(x) > q.w / 2 + 0.005 || Math.abs(y) > q.h / 2 + 0.005 || z < -0.03) continue; const d = Math.max(0, z - q.d); if (d < near) { near = d; best = q; } } if (!best) return null; aim(best); return action(best); },
    /** Co widac z kamery `c`: bryla widzenia jest szersza o kilka stopni, bo w goglach glowa zdazy sie jeszcze obrocic. */
    view(c) { H.group.updateWorldMatrix(true, false); P.copy(c.projectionMatrix); P.elements[0] *= 0.8; P.elements[5] *= 0.8; sight.setFromProjectionMatrix(P.multiply(c.matrixWorldInverse).multiply(H.group.matrixWorld)); H.view(at.setFromMatrixPosition(c.matrixWorld).applyMatrix4(inv.copy(H.group.matrixWorld).invert()), sight); seeing = true; },
    update(state, dt) {
      dt = Math.min(0.1, Math.max(0, dt || 0)); const other = reader.take(state, dt), v = reader.v; if (!reader.S) return; clock += dt; const n = normal(kind, reader.rated || 1); if (other || first) { for (const a of watch.list) a.state = 0; watch.first = true; }
      const p = reader.panel, key = `${isEnglish()}${JSON.stringify(p?.faults?.map(f => [f.key, f.name]))}`; if (p) H.faults = p.faults ?? []; if (reader.rated && (Math.abs(reader.rated / (lastRated || 1e-9) - 1) > 0.05 || key !== faultKey)) { lastRated = reader.rated; faultKey = key; H.scale(n); if (showing > 0) mark(); }
      feed(H, reader, v, n); const jump = first || other || v.again; if (v.again) { coverTo = 0; } if (v.scram && coverTo && !(seen > 0 && over?.cover)) coverTo = 0; cover += clamp(coverTo - cover, -dt * 2.6, dt * 2.6); sig.set('cover', cover);
      const fresh = watch.tick(v, n, dt, v.dead); for (const [k, t] of pressed) { sig.set(k, t > 0 ? 1 : 0); if (t <= 0) pressed.delete(k); else pressed.set(k, t - dt); } sig.tick(dt, jump); if (jump) tape.fill(sig); if (!v.dead) tape.tick(sig, v.dtm || 0, dt, u.uTape.value); if (reader.model || reader.L) first = false;
      // Swiatlo: glowne gasnie z siecia, awaryjne bierze prad z wlasnych akumulatorow, a oko powoli przywyka do ciemnosci.
      const on = v.dark ? 0 : dim, low = v.dark || dim < 0.6; lit = on > lit ? (lit < 0.02 ? 0.05 : Math.min(on, lit + dt * (lit < 0.5 && dim === 1 && Math.sin(clock * 61) > 0.3 ? -0.8 : 1.6))) : Math.max(on, lit - dt * 7); spare += clamp((low ? 1 : 0) - spare, -dt * 2, dt * 5); const want = v.dark ? 1 / (0.42 + 0.58 * Math.max(lit, 0.0)) : 1 + 0.4 * (1 - Math.min(1, lit / 0.5)); gain += (want - gain) * (1 - Math.exp(-dt / 1.4)); if (jump) { lit = on; spare = 1 - on; gain = on ? 1 : 1 / 0.42; }
      if (shiver > 0.02) v.quake = Math.max(v.quake ?? 0, shiver); const warm = room.LIGHT ?? [[1, 0.985, 0.95], [1, 0.80, 0.52]], sh = v.quake > 0.02 ? 1 - 0.25 * Math.abs(Math.sin(clock * 23) * Math.sin(clock * 7.1)) : 1; u.uMain.value.fromArray(warm[0]).multiplyScalar(lit * sh); u.uSpare.value.fromArray(warm[1]).multiplyScalar(spare); u.uGain.value = gain * (room.EXPOSURE ?? 1); u.uPower.value = v.dead ? 0 : 1; if (H.card?.mat) H.card.mat.uniforms.uCore.value.w = watch.beat < 0.5 ? 1 : 0.25;
      horn(speaker(), watch.horn && !v.dead && H.group.visible, fresh); H.group.updateWorldMatrix(true, false); u.uInv.value.copy(H.group.matrixWorld).invert();
      H.time = `${Math.floor(v.t / 3600)}:${String(Math.floor(v.t / 60) % 60).padStart(2, '0')}:${String(Math.floor(v.t) % 60).padStart(2, '0')}`; if (pages.length && api.page === undefined) { api.page = 0; pages.forEach((_, k) => draw(k)); } else if (late) { late(); late = null; } else if (pages.length && (turn += dt) > Math.max(0.12, 0.5 / pages.length)) { turn = 0; for (let i = 0; i < pages.length; i++) { api.page = (api.page + 1) % pages.length; if (!seeing || H.pages.every(q => q.page !== api.page) || H.pages.some(q => q.page === api.page && sight.intersectsSphere(ball.set(at.fromArray(q.place.o), Math.hypot(q.w, q.h) / 2)))) { late = draw(api.page, true); break; } } }
      if (showing > 0 || shown_ > 0) { showing -= dt; shown_ += clamp((showing > 0 ? 1 : 0) - shown_, -dt * 1.4, dt * 2.2); works.visible = shown_ > 0; works.material.uniforms.uShow.value = shown_ * (0.80 + 0.20 * Math.sin(clock * 3.4)); }
      if (keep > 0) { keep -= dt; over = kept; seen = 0.05; } seen -= dt; if (seen <= 0 || typeof over?.name === 'function' && !over.name()) over = null; halo.visible = !!over; note.mesh.visible = !!over; if (over) { const o = over; halo.material.uniforms.uSize.value.set(o.w + 0.004, o.h + 0.004); halo.material.uniforms.uTone.value.set(o.act ? 0xffb52e : 0x9fc8ff); halo.material.uniforms.uBeat.value = o.act ? 1 : 0.55; const z = o.place.move(0, 0, o.d + 0.001); halo.matrix.makeBasis(X.fromArray(z.x), Y.fromArray(z.y), Z.fromArray(z.z)).setPosition(...z.o); halo.matrixWorldNeedsUpdate = true; note.write(typeof o.name === 'function' ? o.name() : tr(o.name ?? ''), o.show?.() ?? (o.idle ? tr('Nieużywane w tej symulacji') : ''), !!o.act, o.more?.()); }
    },
    dispose() { horn(speaker(), false); H.group.traverse(o => { o.geometry?.dispose(); o.material?.dispose(); }); for (const t of loose) t?.dispose(); note.map.dispose(); H.group.removeFromParent(); },
    hall: H, watch, reader, lights, room,
  };
  /** Rysuje strone `k`; `later` odklada wyslanie jej na karte do nastepnej klatki, zeby zadna nie byla dluga. */
  const draw = (k, later) => { const g = pen, key = pages[k].key?.(H, reader, watch); if (key !== undefined && shown[k] === key) return; shown[k] = key; g.setTransform(1, 0, 0, 1, 0, 0); pages[k].draw(g, PW, PH, H, reader, watch, tr); const put = () => { film.image.data.set(g.getImageData(0, 0, PW, PH).data, 4 * PW * PH * k); film.addLayerUpdate(k); film.needsUpdate = true; }; if (later) return put; put(); return null; };
  return api;
}

/** Przepisuje stan elektrowni na liczby dla przyrzadow. */
const PLAIN = ['mw', 'mwe', 'p', 'rods', 'fuel', 'basin', 'cooling', 'voids', 'rpm', 'relief', 'inject', 'leak', 'steam', 'feed', 'feedT', 'level', 'waterT', 'sgLevel', 'sgP', 'vac', 'condT', 'ring', 'prz', 'coolFlow', 'stock', 'dieselLeft', 'batteryLeft', 'mainOpen', 'bypassOpen', 'box', 'h2', 'thrust', 'gas', 'gasOpen'];
function feed(H, reader, v, n) {
  const s = H.sig, on = v.dead ? 0 : 1, two = (k, b, there = true) => { s.set(`${k}.on`, on * (there && b ? 1 : 0)); s.set(`${k}.off`, on * (there && !b ? 1 : 0)); }, I = v.has; for (const k of PLAIN) s.set(k, on * (v[k] ?? 0)); s.set('load', on * 100 * v.load); s.set('ok', on); s.set('target', v.target ?? 0); s.set('scram', on * (v.scram ? 1 : 0)); s.set('auto', on * (reader.panel ? (reader.panel.auto ? 1 : 0) : v.scram ? 0 : 1)); s.set('spent', v.spent ? 1 : 0); s.set('run', on * (!v.scram && v.load > 0.02 ? 1 : 0));
  two('ring', v.ringOn, !!I.ring || !!reader.drum); two('gas', v.gasOpen > 50, !!I.gas); two('feed', v.feedOn, !!I.feed); two('inject', v.injectOn, !!I.inject); two('cool', v.coolOn, !!I.cool); two('main', v.mainOpen > 50, !!I.main); two('bypass', v.bypassOpen > 3, !!I.bypass); two('relief', v.relief > 2); two('shot', v.inject > 1, !!I.inject); two('diesel', v.diesel, !!I.diesel); two('battery', v.batteryOn, !!I.battery); two('grid', !v.lost); two('gen', v.grid);
  const t = Math.floor(v.t); s.set('clock', 1e4 * (Math.floor(t / 3600) % 100) + 100 * (Math.floor(t / 60) % 60) + t % 60); s.set('hand.h', (v.t / 43200) % 1); s.set('hand.m', (t / 3600) % 1); s.set('hand.s', (t % 60) / 60);
  H.faults.slice(0, 8).forEach((f, k) => s.set(`f.${k}`, f.off ? 0 : f.on ? 1 : 0)); for (let k = H.faults.length; k < 8; k++) s.set(`f.${k}`, 0); PACES.forEach((p, k) => s.set(`pace.${k}`, reader.pace === p ? 1 : 0));
  if (s.names.has('rod.0') && reader.L?.grid) { const nx = reader.L.grid[0]; for (let k = 0; k < 24; k++) { const x = nx < 2 ? 0 : k / 23 * (nx - 1), a = Math.floor(x), b = Math.min(nx - 1, a + 1), f = x - a, A = reader.column(a), B = reader.column(b); s.set(`col.${k}`, A[0] < 0 || B[0] < 0 ? -1 : (A[0] + (B[0] - A[0]) * f)); if (!v.dead) { const r = A[1] + (B[1] - A[1]) * f; s.set(`rod.${k}`, r); if (H.notch) s.set(`notch.${k}`, Math.round(H.notch * (1 - r))); } } }
  if (s.names.has('cp.0')) for (let i = 0; i < 12; i++) for (let j = 0; j < 9; j++) { const [q, t] = reader.zone(i / 12, j / 9, 1 / 12, 1 / 9); s.set(`cp.${9 * i + j}`, on * q); s.set(`ct.${9 * i + j}`, on * t); }
}

/** Tarcza selsynu: skala od 0 na gorze do 7 metrow na dole, liczby i kreski. */
function dial(THREE, paint) { const c = new OffscreenCanvas(256, 256), g = c.getContext('2d'); g.translate(128, 128); g.scale(128, 128); paint(g, RAD); const t = new THREE.CanvasTexture(c); t.flipY = true; t.generateMipmaps = true; t.minFilter = THREE.LinearMipmapLinearFilter; t.anisotropy = 4; t.colorSpace = THREE.SRGBColorSpace; t.needsUpdate = true; return t; }

/** Dymek z nazwa przyrzadu i tym, co teraz pokazuje. */
function note_(THREE, paints) {
  const W = 640, h = 240, c = new OffscreenCanvas(W, h), g = c.getContext('2d'), map = new THREE.CanvasTexture(c); map.generateMipmaps = true; map.minFilter = THREE.LinearMipmapLinearFilter; map.anisotropy = 4; const mesh = new THREE.Mesh(new THREE.PlaneGeometry(1, 1), paints.note(map)); mesh.matrixAutoUpdate = false; mesh.matrixWorldAutoUpdate = false; mesh.frustumCulled = false; mesh.renderOrder = 21; mesh.visible = false; let last = '';
  return { mesh, map, tall: h / W, write(a, b, live, more = '') {
    const key = `${a}|${b}|${live}|${more}`; if (key === last) return; last = key; g.clearRect(0, 0, W, h); const fit = (s, px, most) => { let p = px; do g.font = `600 ${p}px Barlow, system-ui, sans-serif`; while (g.measureText(s).width > most && --p > 15); return p; }; g.textBaseline = 'middle'; g.textAlign = 'center';
    // Zdanie wyjasnienia: najwyzej dwa wiersze pod spodem.
    g.font = '500 31px Barlow, system-ui, sans-serif'; const rows = []; for (const s of more ? more.split(' ') : []) { const l = rows.at(-1), t = l ? `${l} ${s}` : s; if (l && g.measureText(t).width <= W - 56) rows[rows.length - 1] = t; else rows.push(s); } const wC = Math.max(0, ...rows.map(s => g.measureText(s).width));
    const two = !!b, H = (two ? 128 : 78) + (rows.length ? 34 * rows.length + 4 : 0), wA = (fit(a, 40, W - 56), g.measureText(a).width), wB = two ? (fit(b, 34, W - 56), g.measureText(b).width) : 0, w = Math.min(W - 4, Math.max(wA, wB, wC) + 52), y = h - H - 4; g.fillStyle = 'rgba(16,19,23,.93)'; g.beginPath(); g.roundRect((W - w) / 2, y, w, H, 14); g.fill(); g.lineWidth = 3; g.strokeStyle = live ? '#ffb52e' : 'rgba(255,255,255,.28)'; g.stroke();
    fit(a, 40, W - 56); g.fillStyle = '#f4f5f2'; g.fillText(a, W / 2, y + (two ? 42 : 41)); if (two) { fit(b, 34, W - 56); g.fillStyle = live ? '#ffc65c' : '#8fe6b0'; g.fillText(b, W / 2, y + 90); } g.font = '500 31px Barlow, system-ui, sans-serif'; g.fillStyle = '#c9d5e0'; rows.forEach((s, k) => g.fillText(s, W / 2, y + (two ? 130 : 80) + 34 * k)); map.needsUpdate = true;
  } };
}

// Brzeczyk i stuk klawisza liczy przegladarka: zadnych nagran, wiec dziala tez w wersji publicznej. Wycisza go przycisk sali i zwykly przelacznik dzwieku strony.
let buzz = null;
function horn(s, on) {
  const x = s?.ctx; if (!x || !s.out) return; if (on && !buzz && s.want !== false) { const o = x.createOscillator(), p = x.createOscillator(), a = x.createGain(), f = x.createBiquadFilter(), g = x.createGain(), k = x.createGain(); o.type = 'square'; o.frequency.value = 620; p.type = 'square'; p.frequency.value = 3.2; k.gain.value = 0.5; a.gain.value = 0.5; p.connect(k).connect(a.gain); f.type = 'lowpass'; f.frequency.value = 1500; g.gain.value = 0; o.connect(f).connect(a).connect(g).connect(s.out); o.start(); p.start(); g.gain.setTargetAtTime(0.035, x.currentTime, 0.05); buzz = { o, p, g, x }; }
  else if (!on && buzz) { const b = buzz; buzz = null; b.g.gain.setTargetAtTime(0, b.x.currentTime, 0.04); b.o.stop(b.x.currentTime + 0.4); b.p.stop(b.x.currentTime + 0.4); }
}
function chirp(s) { const x = s?.ctx; if (!x || !s.out || s.want === false) return; const o = x.createOscillator(), g = x.createGain(), t = x.currentTime; o.type = 'triangle'; o.frequency.setValueAtTime(1900, t); o.frequency.exponentialRampToValueAtTime(420, t + 0.018); g.gain.setValueAtTime(0.10, t); g.gain.exponentialRampToValueAtTime(1e-4, t + 0.045); o.connect(g).connect(s.out); o.start(t); o.stop(t + 0.06); }
export { Place };
