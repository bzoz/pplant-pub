# Wypieka swiatlo jednej sali w Blenderze (Cycles). Wola go `wypiek.py`:
#   blender --background --factory-startup --python piecz.py -- sala.npz wynik.npz probki
import bpy, sys, numpy as np, time
src, out, N = sys.argv[sys.argv.index('--') + 1:]; N = int(N); d = np.load(src); W, H = int(d['W']), int(d['H'])
bpy.ops.wm.read_factory_settings(use_empty=True); s = bpy.context.scene; s.render.engine = 'CYCLES'; c = s.cycles
p = bpy.context.preferences.addons['cycles'].preferences; p.compute_device_type = 'OPTIX'; p.get_devices()
for q in p.devices: q.use = q.type == 'OPTIX'
c.device = 'GPU'; c.samples = N; c.use_adaptive_sampling = False; c.max_bounces = 7; c.diffuse_bounces = 7; c.sample_clamp_indirect = 1; c.use_light_tree = True; s.render.bake.margin = 0; s.render.bake.margin_type = 'EXTEND'; s.render.bake.use_clear = True
s.world = bpy.data.worlds.new('w'); s.world.use_nodes = True; bg = next(n for n in s.world.node_tree.nodes if n.type == 'BACKGROUND'); bg.inputs[0].default_value = (0, 0, 0, 1)
img = bpy.data.images.new('mapa', W, H, alpha=False, float_buffer=True)
# Kolor sciany liczy sie do odbitego swiatla, ale na mape idzie samo swiatlo, wiec sale w innych barwach moga dzielic jedna mape.
m = bpy.data.materials.new('m'); m.use_nodes = True; t = m.node_tree; b = next(n for n in t.nodes if n.type == 'BSDF_PRINCIPLED'); a = t.nodes.new('ShaderNodeVertexColor'); a.layer_name = 'barwa'; t.links.new(a.outputs[0], b.inputs['Base Color']); b.inputs['Roughness'].default_value = 1
for k in ('Specular IOR Level', 'Specular'):
    if k in b.inputs: b.inputs[k].default_value = 0; break
im = t.nodes.new('ShaderNodeTexImage'); im.image = img; t.nodes.active = im
def bryla(name, use):
    I = d['I'].reshape(-1, 3)[use]; used = np.unique(I); back = np.zeros(len(d['P']) // 3, np.int64); back[used] = np.arange(len(used)); I = back[I]; P = d['P'].reshape(-1, 3)[used]; n = d['N'].reshape(-1, 4)[used][:, :3] / 127.0
    y = np.stack([P[:, 0], -P[:, 2], P[:, 1]], 1); nb = np.stack([n[:, 0], -n[:, 2], n[:, 1]], 1); me = bpy.data.meshes.new(name); me.vertices.add(len(y)); me.vertices.foreach_set('co', y.astype(np.float32).ravel()); me.loops.add(I.size); me.loops.foreach_set('vertex_index', I.ravel().astype(np.int32)); me.polygons.add(len(I)); me.polygons.foreach_set('loop_start', np.arange(0, I.size, 3, dtype=np.int32)); me.update(calc_edges=True)
    uv = me.uv_layers.new(name='uv'); uv.data.foreach_set('uv', d['L'].reshape(-1, 2)[used][I.ravel()].astype(np.float32).ravel()); col = me.color_attributes.new('barwa', 'FLOAT_COLOR', 'POINT'); T = (d['T'].reshape(-1, 4)[used] / 255.0) ** 2.2; T[:, 3] = 1; T[:, :3] = np.clip(T[:, :3], .02, .82); col.data.foreach_set('color', T.astype(np.float32).ravel())
    me.polygons.foreach_set('use_smooth', np.ones(len(I), bool)); me.normals_split_custom_set_from_vertices([tuple(v) for v in nb]); me.materials.append(m); o = bpy.data.objects.new(name, me); s.collection.objects.link(o); return o
Q, Z, kr = d['Q'], d['Z'], d['krata']; cel = bryla('cel', (Z == 0) & (Q != 2) & ~kr); reszta = (Z == 1) & (Q != 2) & (Q != 3) & ~kr
if reszta.any(): bryla('kopie', reszta)
# Przez krate widac i swieci, a napis jest przezroczysty: lapia swiatlo, ale go nie zaslaniaja.
cele = [cel]
if ((Z == 0) & (Q != 2) & kr).any(): k = bryla('krata', (Z == 0) & (Q != 2) & kr); k.visible_shadow = k.visible_diffuse = False; cele.append(k)
sets = {}
for l, z in zip(d['lampy'], d['zestawy']):
    x = l; e = bpy.data.lights.new('l', 'AREA'); e.shape = 'RECTANGLE'; e.size = x[9]; e.size_y = x[10]; e.energy = x[11] * x[9] * x[10]; e.color = x[12:15]; e.spread = 3.14159; o = bpy.data.objects.new('l', e); f = lambda v: np.array([v[0], -v[2], v[1]]); n, u = f(x[3:6]), f(x[6:9]); w = -n / np.linalg.norm(n); u = u - w * u.dot(w); u /= np.linalg.norm(u); v = np.cross(w, u); M = np.eye(4); M[:3, 0] = u; M[:3, 1] = v; M[:3, 2] = w; M[:3, 3] = f(x[:3]); from mathutils import Matrix; o.matrix_world = Matrix(M.tolist()); s.collection.objects.link(o); sets.setdefault(str(z), []).append(o)
bpy.context.view_layer.objects.active = cel; [o.select_set(True) for o in cele]; res = {}
# Ktore teksele naleza do bryly: brzegi platow dopelnia `lataj` w `wypiek.py`, bo margines Blendera nachodzi na sasiednie platy.
for k, v in (('Emission Color', (1, 1, 1, 1)), ('Emission Strength', 1)): b.inputs[k].default_value = v
bpy.ops.object.bake(type='EMIT'); b.inputs['Emission Strength'].default_value = 0; a = np.empty(W * H * 4, np.float32); img.pixels.foreach_get(a); res['_pokrycie'] = a.reshape(H, W, 4)[:, :, :3].max(2)
for z, l in sets.items():
    t0 = time.time()
    for k, q in sets.items():
        for o in q: o.hide_render = k != z
    bpy.ops.object.bake(type='DIFFUSE', pass_filter={'DIRECT', 'INDIRECT'}); a = np.empty(W * H * 4, np.float32); img.pixels.foreach_get(a); res[z] = a.reshape(H, W, 4)[:, :, :3].copy(); print('WYPIEK', z, len(l), 'lamp', round(time.time() - t0, 1), 's, srednio', res[z].mean())
# Styk rzeczy z posadzka i katy: ile nieba widac w promieniu metra. `wypiek.py` przyciemnia tym mape, bo pod dziesiatkami lamp cien przy podstawach prawie znika.
for q in sets.values():
    for o in q: o.hide_render = True
s.world.light_settings.distance = 1.1; c.samples = max(64, N // 4); t0 = time.time(); bpy.ops.object.bake(type='AO'); a = np.empty(W * H * 4, np.float32); img.pixels.foreach_get(a); ao = a.reshape(H, W, 4)[:, :, 0].copy(); print('WYPIEK styk', round(time.time() - t0, 1), 's, srednio', ao[ao > 0].mean() if (ao > 0).any() else 0)
np.savez(out, _styk=ao, **res)
