# Skleja obrazki drzew w jeden arkusz: python -I atlas.py rendery web/vr/swiat podglad.jpg
import sys,site; sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageFilter
src,out=sys.argv[1:3]
W,H=384,512; C=np.zeros((4*H,8*W,4),np.float32); N=np.zeros((4*H,8*W,4),np.float32); N[...,:3]=[.5,.5,1]
for i in range(8):
    for j in range(4):
        for k,T in (('c',C),('n',N)): T[j*H:(j+1)*H,i*W:(i+1)*W]=np.asarray(Image.open(f'{src}/{i}_{j}_{k}.png').convert('RGBA'),np.float32)/255
def bleed(A):
    # Barwa wylewa sie poza obrys, zeby przy pomniejszaniu nie bylo ciemnej obwodki.
    a=A[...,3:4]; rgb=A[...,:3]*a; w=a.copy(); r=rgb.copy(); res=np.where(a>0.02,A[...,:3],0); done=a[...,0]>0.02
    for it in range(7):
        s=2**it
        def blur(x):
            y=x.copy()
            for ax in (0,1):
                y=(y+np.roll(y,s,ax)+np.roll(y,-s,ax))/3
            return y
        r=blur(r); w=blur(w); m=(~done)&(w[...,0]>1e-4); res[m]=(r/np.maximum(w,1e-6))[m]; done|=m
    m=~done; res[m]=(rgb.sum((0,1))/a.sum()); return res
c=bleed(C); n=bleed(N)
print('srednie', [np.round((C[...,:3]*C[...,3:4])[:, i*W:(i+1)*W].sum((0,1))/C[:, i*W:(i+1)*W,3].sum()*255).astype(int).tolist() for i in range(8)])
a=C[...,3]
im=Image.fromarray((np.dstack([c,a])*255+.5).astype(np.uint8)); im.save(out+'/drzewa.webp',quality=78,alpha_quality=70,method=6,exact=True)
Image.fromarray((n*255+.5).astype(np.uint8)).resize((8*W//2,4*H//2),Image.LANCZOS).save(out+'/drzewa-n.webp',quality=80,method=6)
bg=np.ones_like(c)*np.array([.55,.62,.72]); Image.fromarray(((c*a[...,None]+bg*(1-a[...,None]))*255).astype(np.uint8)).resize((1536,1024)).save(sys.argv[3])
