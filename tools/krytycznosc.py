import numpy as np, time, sys
try:
    import scipy.sparse as sp, scipy.sparse.linalg as sl
except ImportError:
    sys.exit("brak scipy")
W,H=112,200; X0,Y0=114,180   # wycinek wokol zbiornika
def geom(rodx,fuelx,lift,dens,rw=1,vessel=True):
    F=np.zeros((H,W));Wa=np.zeros((H,W));R=np.zeros((H,W))
    yy,xx=np.mgrid[0:H,0:W]; X=xx+X0+.5;Y=yy+Y0+.5
    ins=np.hypot(X-170,np.maximum(np.maximum(236-Y,Y-322),0))<48
    Wa[ins&(Y>262)]=1
    core=(Y>286)&(Y<337)&ins; Wa[core]=dens; Wa[ins&(Y>262)&(Y<=286)]=(1+dens)/2
    for x in fuelx:
        a=x-X0; Wa[289-Y0:335-Y0,a-2:a+3]=0; F[290-Y0:334-Y0,a-1:a+2]=1
    for x in rodx:
        a=x-X0; Wa[290-lift-Y0:334-lift-Y0,a-rw:a+rw+1]=0; R[290-lift-Y0:334-lift-Y0,a-rw:a+rw+1]=1
    def sm(A):
        k=np.array([.125,.75,.125]); 
        for ax in(0,1): A=k[0]*np.roll(A,1,ax)+k[1]*A+k[2]*np.roll(A,-1,ax)
        return A
    return sm(F),sm(Wa),sm(R)
def crit(F,Wa,R,T,epi):
    F=F/(1+(T-20)*6e-4); n=W*H
    e=np.ones(n); L=sp.diags([-4*e,np.where(np.arange(n)%W==W-1,0,1)[:-1],np.where(np.arange(n)%W==0,0,1)[1:],e[:-W],e[:-W]],[0,1,-1,W,-W],format='csc')
    f,w,r=F.ravel(),Wa.ravel(),R.ravel()
    A1=sl.splu((-.2*L+sp.diags(.035*w+.006*f+epi*np.minimum(r,1)+.002)).tocsc())
    A2=sl.splu((-.12*L+sp.diags(.12*f+.0022*w+.6*np.minimum(r,1)+.0015)).tocsc())
    s=f.copy(); k=1
    for _ in range(400):
        th=A2.solve(.035*w*A1.solve(s)); q=2.4*.1*f*th; k=q.sum()/s.sum(); s=q/k
    return 1/k
C=170
lay={'4+5':([C-36,C-18,C,C+18,C+36],[C-27,C-9,C+9,C+27],1)}
for n,(r,f,rw) in lay.items():
    print(n,"zimny wsun/pol/wys, gestosc .6 500C, .3:",*[f"{crit(*geom(r,f,l,d,rw),T,.08):.3f}" for d,T in((1,200),(.6,500),(.3,500)) for l in(0,22,44)],flush=True)
