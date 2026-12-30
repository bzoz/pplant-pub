# Zdjecia materialow -> arkusze strony: python -I materialy.py pobrane web/vr/swiat
import sys,site; sys.path.append(site.getusersitepackages())
import numpy as np,glob
from PIL import Image
src,out=sys.argv[1:3]
def im(t,k,mode,n):
    p=glob.glob(f'{src}/tex/{t}/{k}.*')[0]; return np.asarray(Image.open(p).convert(mode).resize((n,n),Image.LANCZOS),np.float32)/255
lin=lambda c: np.where(c<.04045,c/12.92,((c+.055)/1.055)**2.4); srgb=lambda c: np.where(c<.0031308,c*12.92,1.055*np.maximum(c,1e-9)**(1/2.4)-.055)
# Arkusz szary z czterema polami: jasnosc, chropowatosc i nachylenie w obu kierunkach.
def sheet(t,o,n,q,flat=0.0,ao=1.0):
    c=lin(im(t,'Diffuse','RGB',n))@np.array([.2126,.7152,.0722])
    if flat: # Zdejmuje plamy wieksze niz osma czesc obrazka, zeby powtarzanie nie rzucalo sie w oczy.
        f=np.fft.fft2(c); k=np.hypot(*np.meshgrid(np.fft.fftfreq(n)*n,np.fft.fftfreq(n)*n)); low=np.fft.ifft2(f*np.exp(-(k/4)**2)).real; c=c-(low-c.mean())*flat
    c=c*(1+(im(t,'AO','L',n)-1)*ao) if glob.glob(f'{src}/tex/{t}/AO.*') else c
    r=im(t,'Rough','L',n); N=im(t,'nor_gl','RGB',n)*2-1; g=N[...,:2]/np.maximum(N[...,2:],.3)
    A=[np.clip(c/c.mean()*.5,0,1),np.clip(.5+r-r.mean(),0,1),np.clip(.5+g[...,0]/2.4,0,1),np.clip(.5+g[...,1]/2.4,0,1)]
    S=np.block([[A[0],A[1]],[A[2],A[3]]]); Image.fromarray((S*255+.5).astype(np.uint8)).save(f'{out}/{o}.webp',quality=q,method=6); print(o,'sr. chropowatosc',r.mean().round(2),'rozrzut jasnosci',(c/c.mean()).std().round(3))
sheet('concrete_wall_008','beton',1024,78,.7); sheet('box_profile_metal_sheet','blacha',1024,80,.6); sheet('green_metal_rust','stal',512,86,.8); sheet('asphalt_02','asfalt',512,70,.5); sheet('excavated_soil_wall','grunt',512,62,.4); sheet('bitumen','papa',512,84,.3); sheet('concrete_floor_worn_001','posadzka',512,84,.6); sheet('gravel_floor_02','zwir',512,60,.8)
def colour(t,o,n,q,to=None,mix=0,flat=.7):
    c=lin(im(t,'Diffuse','RGB',n)); k=np.hypot(*np.meshgrid(np.fft.fftfreq(n)*n,np.fft.fftfreq(n)*n))
    for i in range(3): low=np.fft.ifft2(np.fft.fft2(c[...,i])*np.exp(-(k/3)**2)).real; c[...,i]-=(low-c[...,i].mean())*flat
    if glob.glob(f'{src}/tex/{t}/AO.*'): c*=im(t,'AO','L',n)[...,None]
    if to: m=c.mean((0,1)); T=lin(np.array(to)/255.); c=c*(1-mix)*(T/m)+mix*(c@np.array([.2126,.7152,.0722]))[...,None]*T/(m@np.array([.2126,.7152,.0722]))
    Image.fromarray((np.clip(srgb(c),0,1)*255+.5).astype(np.uint8)).save(f'{out}/{o}.webp',quality=q,method=6)
colour('grass_ground','trawa',1024,84,(92,98,54),.25); colour('forrest_ground_01','laka',1024,66,(104,108,62),.3); colour('farm_soil','gleba',512,80,(98,80,58),.3)
