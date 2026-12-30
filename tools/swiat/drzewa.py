# Drzewa jako obrazki z kilku wysokosci: blender -b --factory-startup -Y --python drzewa.py -- katalog_modeli katalog_wynikow
import bpy,sys,math,json,os
from mathutils import Vector,Matrix
src,out=sys.argv[sys.argv.index('--')+1:][:2]
TREES=[('fir_tree_01','fir_tree_01_a_LOD1'),('fir_tree_01','fir_tree_01_b_LOD1'),('pine_tree_01','pine_tree_01_a_LOD1'),('pine_tree_01','pine_tree_01_c_LOD1'),('jacaranda_tree','jacaranda_tree_LOD1'),('tree_small_02','tree_small_02_LOD1'),('island_tree_01','island_tree_01_LOD1'),('searsia_lucida','searsia_lucida_a_LOD1')]
ELEV=[4,22,45,75]
W,H=384,512
bpy.ops.wm.read_factory_settings(use_empty=True)
sc=bpy.context.scene; sc.render.engine='CYCLES'
p=bpy.context.preferences.addons['cycles'].preferences; p.compute_device_type='OPTIX'; p.get_devices()
for d in p.devices: d.use=d.type=='OPTIX'
sc.cycles.device='GPU'; sc.cycles.samples=48; sc.cycles.use_denoising=False; sc.cycles.transparent_max_bounces=64; sc.cycles.max_bounces=2
sc.render.film_transparent=True; sc.render.resolution_x=W; sc.render.resolution_y=H; sc.render.image_settings.file_format='PNG'; sc.render.image_settings.color_mode='RGBA'; sc.render.image_settings.color_depth='8'; sc.render.use_persistent_data=True
cam=bpy.data.objects.new('cam',bpy.data.cameras.new('cam')); sc.collection.objects.link(cam); cam.data.type='ORTHO'; cam.data.clip_end=500; sc.camera=cam
info=[]
def prep(m,axes,mid,rad):
    t=m.node_tree; n=t.nodes; l=t.links
    outn=next((x for x in n if x.type=='OUTPUT_MATERIAL' and x.is_active_output),None) or next(x for x in n if x.type=='OUTPUT_MATERIAL')
    if 'pokaz' in n: b,a=n['pokaz'],None
    pr=next((x for x in n if x.type=='BSDF_PRINCIPLED'),None)
    col=pr.inputs['Base Color'].links[0].from_socket if pr and pr.inputs['Base Color'].links else None
    if col is None or 'leaves' in m.name or 'lucida' in m.name:
        q=[x for x in n if x.type=='TEX_IMAGE' and x.image and '_diff' in x.image.name]
        if q: col=q[0].outputs['Color']
    al=pr.inputs['Alpha'].links[0].from_socket if pr and pr.inputs['Alpha'].links else None
    if al is None:
        for x in n:
            if x.type=='MIX_SHADER' and x.inputs[0].links and any(y.links and y.links[0].from_node.type=='BSDF_TRANSPARENT' for y in x.inputs[1:]):
                al=x.inputs[0].links[0].from_socket
    if al is None:
        for x in n:
            if x.type=='TEX_IMAGE' and x.image and 'alpha' in x.image.name: al=x.outputs['Color']
    ao=n.new('ShaderNodeAmbientOcclusion'); ao.inputs['Distance'].default_value=rad*0.35; ao.samples=8
    k=n.new('ShaderNodeMapRange'); k.inputs['To Min'].default_value=0.30; l.new(ao.outputs['AO'],k.inputs['Value'])
    mul=n.new('ShaderNodeVectorMath'); mul.operation='SCALE'
    if col: l.new(col,mul.inputs[0])
    else: mul.inputs[0].default_value=pr.inputs['Base Color'].default_value[:3] if pr else (.2,.15,.1)
    l.new(k.outputs['Result'],mul.inputs['Scale'])
    g=n.new('ShaderNodeNewGeometry')
    # Normalna polaczona z kula korony: korona swieci sie jak bryla, a nie jak szum listkow.
    sub=n.new('ShaderNodeVectorMath'); sub.operation='SUBTRACT'; sub.inputs[1].default_value=mid; l.new(g.outputs['Position'],sub.inputs[0])
    nn=n.new('ShaderNodeVectorMath'); nn.operation='NORMALIZE'; l.new(sub.outputs[0],nn.inputs[0])
    ad=n.new('ShaderNodeVectorMath'); ad.operation='MULTIPLY_ADD'; ad.inputs[1].default_value=(1.2,)*3; l.new(nn.outputs[0],ad.inputs[0]); l.new(g.outputs['Normal'],ad.inputs[2])
    no=n.new('ShaderNodeVectorMath'); no.operation='NORMALIZE'; l.new(ad.outputs[0],no.inputs[0])
    cb=n.new('ShaderNodeCombineXYZ'); dots=[]
    for i in range(3):
        d=n.new('ShaderNodeVectorMath'); d.operation='DOT_PRODUCT'; l.new(no.outputs[0],d.inputs[0]); dots.append(d)
        q=n.new('ShaderNodeMath'); q.operation='MULTIPLY_ADD'; q.inputs[1].default_value=.5; q.inputs[2].default_value=.5; l.new(d.outputs['Value'],q.inputs[0]); l.new(q.outputs[0],cb.inputs[i])
    e=n.new('ShaderNodeEmission'); mx=n.new('ShaderNodeMixShader'); tr=n.new('ShaderNodeBsdfTransparent')
    l.new(tr.outputs[0],mx.inputs[1]); l.new(e.outputs[0],mx.inputs[2])
    if al: l.new(al,mx.inputs[0])
    else: mx.inputs[0].default_value=1
    l.new(mx.outputs[0],outn.inputs['Surface'])
    return lambda kind: l.new(mul.outputs[0] if kind=='c' else cb.outputs[0],e.inputs['Color']),dots
for i,(f,name) in enumerate(TREES):
    path=os.path.join(src,f,f+'.blend')
    with bpy.data.libraries.load(path,link=False) as (a,b): b.objects=[name]
    o=b.objects[0]; sc.collection.objects.link(o); o.location=(0,0,0)
    if o.animation_data: o.animation_data_clear()
    bpy.context.view_layer.update()
    P=[o.matrix_world@Vector(c) for c in o.bound_box]; lo=[min(q[k] for q in P) for k in range(3)]; hi=[max(q[k] for q in P) for k in range(3)]
    h=hi[2]; wide=max(hi[0]-lo[0],hi[1]-lo[1]); o.location=(-(lo[0]+hi[0])/2 if f in('jacaranda_tree',) else 0,-(lo[1]+hi[1])/2 if f in('jacaranda_tree',) else 0,0); bpy.context.view_layer.update()
    S=h*1.05 if f not in('jacaranda_tree','island_tree_01','tree_small_02','searsia_lucida') else max(h,wide)*1.1; ww=wide*1.12; cam.data.sensor_fit='VERTICAL'; sc.render.pixel_aspect_x=1; sc.render.pixel_aspect_y=max(1,S*.75/ww); sc.render.pixel_aspect_x=max(1,ww/(S*.75)); mid=(0,0,h*0.55); rad=max(h,wide)/2
    sets=[prep(m,None,mid,rad) for m in {s.material for s in o.material_slots if s.material}]
    for j,e in enumerate(ELEV):
        a=math.radians(e); back=Vector((0,-math.cos(a),math.sin(a))); right=Vector((1,0,0)); up=back.cross(right)
        c=Vector((0,0,h/2)); M=Matrix((right,up,back)).transposed().to_4x4(); M.translation=c+back*200; cam.matrix_world=M; cam.data.ortho_scale=S
        for g,dots in sets:
            for d,v in zip(dots,(right,up,back)): d.inputs[1].default_value=v
        for kind in 'cn':
            for g,_ in sets: g(kind)
            sc.view_settings.view_transform='Standard' if kind=='c' else 'Raw'
            sc.render.filepath=os.path.join(out,f'{i}_{j}_{kind}.png'); bpy.ops.render.render(write_still=True)
    info.append(dict(name=f,h=h,S=S,wide=wide,ww=ww)); print('DRZEWO',i,name,round(h,2),round(S,2),round(wide,2),flush=True)
    bpy.data.objects.remove(o,do_unlink=True); bpy.ops.outliner.orphans_purge(do_recursive=True)
json.dump(info,open(os.path.join(out,'info.json'),'w'))
