# Zdjecia nieba HDR -> obrazki strony: python -I niebo.py pobrane web/vr/swiat podglad
import sys,site; sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image
src,out=sys.argv[1:3]
def rgbe(p):
    b=open(p,'rb').read(); i=b.index(b'\n\n')+2; j=b.index(b'\n',i); q=b[i:j].split(); H,W=int(q[1]),int(q[3]); a=np.frombuffer(b,np.uint8,offset=j+1); o=0; M=np.zeros((H,4,W),np.uint8)
    for y in range(H):
        assert a[o]==2 and a[o+1]==2; o+=4
        for c in range(4):
            x=0
            while x<W:
                n=int(a[o]); o+=1
                if n>128: M[y,c,x:x+n-128]=a[o]; o+=1; x+=n-128
                else: M[y,c,x:x+n]=a[o:o+n]; o+=n; x+=n
    e=M[:,3].astype(np.int32); f=np.where(e>0,np.ldexp(1.,e-136),0.); return (M[:,:3].transpose(0,2,1)*f[...,None]).astype(np.float32)
LOG=np.log2(1+16*8.)
for name,o,q in (('kloofendal_48d_partly_cloudy_puresky','niebo-dzien',88),('kloppenheim_06_puresky','niebo-zmierzch',88)):
    I=rgbe(f'{src}/hdr/{name}.hdr'); H,W,_=I.shape
    if 'zmierzch' in o: k=int(I.sum(-1).argmax())%W; I=np.roll(I,int(((140+85.3)/360)*W)-k,1)
    Y=I@np.array([.2126,.7152,.0722]); k=Y.argmax(); y,x=divmod(k,W); el=90-(y+.5)/H*180; az=(x+.5)/W*360
    th=(np.arange(H)+.5)/H*np.pi; w=np.sin(th)[:,None]*(np.pi/H)*(2*np.pi/W); up=th<np.pi/2
    # Slonce osobno: krazek o srednicy kilku stopni wokol najjasniejszego punktu.
    v=np.stack([np.sin(th)[:,None]*np.cos((np.arange(W)+.5)/W*2*np.pi),np.repeat(np.cos(th)[:,None],W,1),np.sin(th)[:,None]*np.sin((np.arange(W)+.5)/W*2*np.pi)],-1); s=v[y,x]; near=(v@s)>np.cos(np.radians(4))
    sun=(I*(w*near)[...,None]).sum((0,1)); sky=np.where(near[...,None],0,I); E=(sky*(w*np.maximum(np.cos(th),0)[:,None])[...,None]).sum((0,1)); mean=(sky[up]*np.repeat(w[up],W,1)[...,None]).sum((0,1))/(2*np.pi)
    print(o,'slonce elew %.1f az %.1f'%(el,az),'E slonca',sun.round(3),'E nieba',E.round(3),'srednia',mean.round(3),'max',Y.max())
    g=0.42/(mean@np.array([.2126,.7152,.0722])); print('  skala',round(float(g),3))
    n=int(H*94/180); W2=6144; A=np.clip(np.log2(1+8*np.maximum(I[:n]*g,0))/LOG,0,1); Image.fromarray((A*255+.5).astype(np.uint8)).resize((W2,int(W2*n/W)),Image.LANCZOS).save(f'{out}/{o}.webp',quality=q,method=6); Image.fromarray((np.clip(I[:n]*g*.8,0,1)**(1/2.2)*255).astype(np.uint8)).resize((1600,420)).save(f'{sys.argv[3]}/{o}.jpg')
