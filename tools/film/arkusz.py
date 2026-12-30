from PIL import Image, ImageDraw; import glob, sys, pathlib
f=sorted(glob.glob("target/film/klatki/*.jpg")); k=6; w,h=320,180
for c in range(0,len(f),36):
    q=f[c:c+36]; W=Image.new("RGB",(k*w,-(-len(q)//k)*h))
    for i,n in enumerate(q):
        a=Image.open(n).resize((w,h)); ImageDraw.Draw(a).text((5,4),pathlib.Path(n).stem,fill="yellow",stroke_width=1,stroke_fill="black"); W.paste(a,(i%k*w,i//k*h))
    W.save(f"target/film/ark{c//36}.png")
