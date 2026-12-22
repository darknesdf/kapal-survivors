# Poles sprite: garis tepi + cahaya kiri-atas, dan air baru. Jalankan SEKALI setelah make_sprites.py
from PIL import Image, ImageDraw
import math, random, os
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets', 'sprites'))
for n in 'ship shark jelly pirate crab kraken anchor harpoon ball mine pearl'.split():
    im = Image.open(n+'.png').convert('RGBA'); w,h = im.size
    out = Image.new('RGBA',(w+2,h+2)); out.paste(im,(1,1))
    src = out.copy(); a = src.load(); o = out.load()
    solid = lambda x,y: 0<=x<w+2 and 0<=y<h+2 and a[x,y][3]>128
    for y in range(h+2):
        for x in range(w+2):
            if solid(x,y):
                r,g,b,al = a[x,y]
                k = 1.3 if not solid(x-1,y) or not solid(x,y-1) else 0.7 if not solid(x+1,y) or not solid(x,y+1) else 1.08-0.2*y/h
                o[x,y] = (min(255,int(r*k)),min(255,int(g*k)),min(255,int(b*k)),al)
            elif any(solid(x+i,y+j) for i,j in ((1,0),(-1,0),(0,1),(0,-1))):
                o[x,y] = (12,20,42,235)
    out.save(n+'.png')
for i in range(4):
    random.seed(i+5)
    im = Image.new('RGBA',(32,32)); p = im.load()
    for y in range(32):
        for x in range(32):
            v = math.sin((x+2*y)*math.tau/32)*math.sin((2*x-y)*math.tau/32)
            c = (20,80,121) if v>0.35 else (18,74,114) if v<-0.35 else (19,77,118)
            p[x,y] = c+(255,)
    d = ImageDraw.Draw(im)
    for _ in range([1,2,3,4][i]):
        x,y = random.randint(3,22), random.randint(4,27)
        d.line([(x,y+1),(x+2,y),(x+5,y),(x+7,y+1)], fill=(70,150,185,255))
        d.point((x+3,y), fill=(170,225,235,255))
    im.save(f'water{i}.png')
# layar pada kapal
for n,cloth,flag in (('ship',(244,236,214),(230,60,60)),('pirate',(60,60,72),(235,235,235))):
    im = Image.open(n+'.png').convert('RGBA'); w,h = im.size; d = ImageDraw.Draw(im); c = w//2
    for top,half in ((int(h*.28),w//2-1),(int(h*.58),w//2-2)):
        d.polygon([(c-half,top+3),(c-half+2,top),(c+half-2,top),(c+half,top+3),(c,top+5)], fill=cloth, outline=(12,20,42))
    d.line([(c,int(h*.14)),(c,int(h*.28))], fill=(90,55,35))
    d.rectangle([c+1,int(h*.14),c+3,int(h*.14)+2], fill=flag)
    im.save(n+'.png')
