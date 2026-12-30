# Liczy swiatlo jednej sterowni: dwie mapy swiatla (lampy glowne i awaryjne) i dwa obrazy sali dookola, do odbic.
# Uruchamia go tools/sterownia/swiatlo.py: blender -b -P tools/blender/sterownia.py -- sala.npz katalog bok probki
import bpy, sys, os, time
import numpy as np
src, out, size, samples = sys.argv[sys.argv.index('--') + 1:][:4]; size, samples = int(size), int(samples)
D = np.load(src); P, I, L, A, G, R, lit, eye = D['p'], D['i'], D['l'], D['a'], D['g'], D['r'], int(D['lit']), D['eye']
bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene; sc.render.engine = 'CYCLES'; cy = sc.cycles
prefs = bpy.context.preferences.addons['cycles'].preferences
for kind in ('OPTIX', 'CUDA'):
    try:
        prefs.compute_device_type = kind; prefs.get_devices(); on = [d for d in prefs.devices if d.type == kind]
        if on:
            for d in prefs.devices: d.use = d.type == kind
            cy.device = 'GPU'; break
    except Exception as e: print('brak', kind, e)
print('URZADZENIE', cy.device, prefs.compute_device_type)
cy.samples = samples; cy.max_bounces = 10; cy.diffuse_bounces = 8; cy.glossy_bounces = 3; cy.use_adaptive_sampling = False; cy.sample_clamp_indirect = 8; cy.caustics_reflective = False; cy.caustics_refractive = False
world = bpy.data.worlds.new('w'); sc.world = world; world.use_nodes = True; world.node_tree.nodes['Background'].inputs[0].default_value = (0, 0, 0, 1)
power = {}
def material(name, metal, glow):
    m = bpy.data.materials.new(name); m.use_nodes = True; n = m.node_tree.nodes; b = n['Principled BSDF']; at = n.new('ShaderNodeAttribute'); at.attribute_name = 'barwa'; m.node_tree.links.new(at.outputs['Color'], b.inputs['Base Color'])
    b.inputs['Roughness'].default_value = 0.45; b.inputs['Metallic'].default_value = metal; b.inputs['Specular IOR Level'].default_value = 0.3
    if glow: m.node_tree.links.new(at.outputs['Color'], b.inputs['Emission Color']); b.inputs['Emission Strength'].default_value = 0; power.setdefault(glow, []).append(b.inputs['Emission Strength'])
    return m
KINDS = [(0, 0), (1, 0), (0, 1), (0, 2), (0, 3)]
MATS = [material(f'm{k}', *q) for k, q in enumerate(KINDS)]
def solid(name, tris, uv):
    used, idx = np.unique(tris.reshape(-1), return_inverse=True); v = P[used]; me = bpy.data.meshes.new(name); me.vertices.add(len(used)); me.vertices.foreach_set('co', np.stack([v[:, 0], -v[:, 2], v[:, 1]], 1).ravel()); n = len(tris)
    me.loops.add(3 * n); me.loops.foreach_set('vertex_index', idx.astype(np.int32)); me.polygons.add(n); me.polygons.foreach_set('loop_start', np.arange(0, 3 * n, 3, dtype=np.int32)); me.polygons.foreach_set('loop_total', np.full(n, 3, np.int32))
    first = tris[:, 0]; glow, metal = G[first, 0], G[first, 1] > 127; me.polygons.foreach_set('material_index', np.where(glow > 0, 1 + np.minimum(glow, 3), metal.astype(np.int32)).astype(np.int32))
    for m in MATS: me.materials.append(m)
    c = me.attributes.new('barwa', 'FLOAT_COLOR', 'POINT'); c.data.foreach_set('color', np.concatenate([A[used], np.ones((len(used), 1))], 1).astype(np.float32).ravel())
    if uv: q = me.uv_layers.new(name='swiatlo'); q.data.foreach_set('uv', L[tris.reshape(-1)].astype(np.float32).ravel())
    me.update(calc_edges=True); ob = bpy.data.objects.new(name, me); sc.collection.objects.link(ob); return ob
T = I.reshape(-1, 3); room = solid('sala', T[T[:, 0] < lit], True); rest = T[T[:, 0] >= lit]
small = solid('przyrzady', rest, False) if len(rest) else None
img = bpy.data.images.new('mapa', size, size, alpha=False, float_buffer=True)
for m in MATS: q = m.node_tree.nodes.new('ShaderNodeTexImage'); q.image = img; m.node_tree.nodes.active = q; q.select = True
cam = bpy.data.objects.new('oko', bpy.data.cameras.new('oko')); sc.collection.objects.link(cam); sc.camera = cam; cam.location = (eye[0], -eye[2], eye[1]); cam.rotation_euler = (np.pi / 2, 0, 0); cam.data.type = 'PANO'; cam.data.panorama_type = 'EQUIRECTANGULAR'; cam.data.clip_start = 0.02
sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = 1536, 768, 100; sc.render.image_settings.file_format = 'OPEN_EXR'; sc.render.image_settings.color_depth = '32'; sc.view_settings.view_transform = 'Raw' if 'Raw' in [i.identifier for i in type(sc.view_settings).bl_rna.properties['view_transform'].enum_items] else sc.view_settings.view_transform
bpy.context.view_layer.objects.active = room; room.select_set(True); sc.render.bake.use_pass_direct = True; sc.render.bake.use_pass_indirect = True; sc.render.bake.use_pass_color = False; sc.render.bake.margin = 2; sc.render.bake.use_clear = True
def clean(img, name):
    'Odszumia mape swiatla ta sama siecia, ktora czysci obrazy Cycles.'
    a = np.empty(size * size * 4, np.float32); img.pixels.foreach_get(a); np.save(os.path.join(out, f'{name}-surowe.npy'), a.reshape(size, size, 4)[..., :3]); f = os.path.join(out, 'surowa.exr'); img.filepath_raw = f; img.file_format = 'OPEN_EXR'; img.save(); raw = bpy.data.images.load(f, check_existing=False); raw.colorspace_settings.name = 'Non-Color'
    old = sc.render.resolution_x, sc.render.resolution_y, sc.camera, sc.render.filepath; sc.use_nodes = True; t = sc.node_tree; t.nodes.clear(); a, d, c = t.nodes.new('CompositorNodeImage'), t.nodes.new('CompositorNodeDenoise'), t.nodes.new('CompositorNodeComposite'); a.image = raw; d.prefilter = 'NONE'; t.links.new(a.outputs[0], d.inputs[0]); t.links.new(d.outputs[0], c.inputs[0])
    sc.render.resolution_x = sc.render.resolution_y = size; sc.render.filepath = os.path.join(out, 'czysta.exr'); bpy.ops.render.render(write_still=True); e = bpy.data.images.load(sc.render.filepath, check_existing=False); e.colorspace_settings.name = 'Non-Color'; b = np.empty(size * size * 4, np.float32); e.pixels.foreach_get(b); img.pixels.foreach_set(b); bpy.data.images.remove(e); bpy.data.images.remove(raw); sc.use_nodes = False; sc.render.resolution_x, sc.render.resolution_y, sc.camera, sc.render.filepath = old
# Metal nie ma swiatla rozproszonego, wiec na czas mapy udaje farbe.
for name, glow in (('glowne', 1), ('awaryjne', 2)):
    for g, l in power.items():
        for s in l: s.default_value = 10.0 if g == glow else 0.0
    t = time.time(); cy.samples = samples; cy.use_denoising = False; small and setattr(small, 'hide_render', True); MATS[1].node_tree.nodes['Principled BSDF'].inputs['Metallic'].default_value = 0; bpy.ops.object.bake(type='DIFFUSE'); clean(img, name); a = np.empty(size * size * 4, np.float32); img.pixels.foreach_get(a); np.save(os.path.join(out, f'{name}.npy'), a.reshape(size, size, 4)[..., :3]); print('MAPA', name, round(time.time() - t, 1), 's')
    t = time.time(); cy.samples = 256; cy.use_denoising = True; small and setattr(small, 'hide_render', False); MATS[1].node_tree.nodes['Principled BSDF'].inputs['Metallic'].default_value = 1; f = os.path.join(out, f'{name}.exr'); sc.render.filepath = f; bpy.ops.render.render(write_still=True); e = bpy.data.images.load(f); e.colorspace_settings.name = 'Non-Color'; w, h = e.size; b = np.empty(w * h * 4, np.float32); e.pixels.foreach_get(b); np.save(os.path.join(out, f'{name}-dookola.npy'), b.reshape(h, w, 4)[..., :3]); print('OBRAZ', name, round(time.time() - t, 1), 's')
