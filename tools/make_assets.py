#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#facc15"; ACCENT2 = "#f59e0b"
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(t=0.0):
    W,H=1200,750
    img=Image.new("RGB",(W,H),(20,16,3)); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H):
        d.line([(0,y),(W,y)],fill=(int(20+16*y/H),int(16+10*y/H),int(3+5*y/H)))
    d.ellipse([780,-280,1340,280],fill=hx(ACCENT)+(44,))
    d.ellipse([-240,440,320,940],fill=hx(ACCENT2)+(38,))
    d.rounded_rectangle([48,36,700,92],28,fill=(255,255,255,18),outline=(255,255,255,45))
    d.text((72,50),"ARA 2099 · Central Autonomous Futures Hub",font=font(24,True),fill=(254,252,232))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72
        d.rounded_rectangle([x,36,x+60,92],28,fill=hx(ACCENT) if i==0 else (255,255,255,20))
        d.text((x+16,52),lab,font=font(20,True),fill=(20,16,3) if i==0 else (254,243,199))
    d.text((52,118),"Autonomy hub ring · 2000-2098",font=font(30,True),fill=(254,252,232))
    d.rounded_rectangle([48,180,820,690],32,fill=(255,255,255,14),outline=hx(ACCENT)+(120,),width=2)
    cx,cy,rx,ry=434,435,300,195
    d.ellipse([cx-rx,cy-ry,cx+rx,cy+ry],outline=hx(ACCENT),width=7)
    d.ellipse([cx-rx*0.72,cy-ry*0.72,cx+rx*0.72,cy+ry*0.72],outline=(113,63,18),width=3)
    cols=[hx(ACCENT),(253,230,138),hx(ACCENT2),(254,240,138)]
    for i in range(24):
        a=2*math.pi*i/24 + t*0.6
        x,y=cx+rx*math.cos(a),cy+ry*math.sin(a)
        d.line([(cx,cy),(x,y)],fill=(113,63,18,150),width=2)
        r=13 if i%3==0 else 9
        d.ellipse([x-r,y-r,x+r,y+r],fill=cols[i%4],outline=(20,16,3),width=3)
    d.ellipse([cx-72,cy-72,cx+72,cy+72],fill=(20,16,3),outline=hx(ACCENT),width=6)
    d.text((cx-38,cy-34),"99",font=font(56,True),fill=hx(ACCENT))
    d.text((cx-52,cy+30),"AGENTS",font=font(20,True),fill=(254,243,199))
    cards=[("CATALOG","99"),("GO / TS / PY","25 · 25 · 25"),("RUST","24")]
    for i,(lab,val) in enumerate(cards):
        y=180+i*132
        d.rounded_rectangle([852,y,1152,y+112],28,fill=(255,255,255,18),outline=(255,255,255,45))
        d.text((880,y+18),lab,font=font(18,True),fill=hx(ACCENT))
        d.text((880,y+48),val,font=font(34,True),fill=(255,255,255))
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
