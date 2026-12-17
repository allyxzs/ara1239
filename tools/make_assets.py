#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, deterministic)."""
from PIL import Image, ImageDraw, ImageFont
import os
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
BG = "#1c0a0e"; ACCENT = "#fb7185"; ACCENT2 = "#f43f5e"; TEXT = "#fff1f2"; MUTED = "#e0b3ba"
TITLE = "ARA 1239 · Maintenance Simulator"
METRICS = [('BEST SAVINGS', '$23,010'), ('SCENARIOS', '5'), ('DOWNTIME', '98.3 h'), ('ADOPT', '3')]
BARS = [('Press', 23010), ('Oven', 11900), ('Pump', 4800), ('Mixer', 0), ('Crane', -3740)]
def font(sz, bold=False):
    names = ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
    for n in names:
        if os.path.exists(n): return ImageFont.truetype(n, sz)
    return ImageFont.load_default()
def hexrgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def frame(progress=1.0):
    img = Image.new("RGB",(1200,750),hexrgb(BG)); d = ImageDraw.Draw(img,"RGBA")
    d.ellipse([-220,-260,520,300],fill=hexrgb("#881337"))
    d.ellipse([820,420,1420,980],fill=hexrgb("#4c0519"))
    d.rounded_rectangle([48,40,300,92],26,fill=(255,255,255,22),outline=(255,255,255,50))
    d.text((72,54),"ARA 1239",font=font(28,True),fill=hexrgb(TEXT))
    for i,l in enumerate(["EN","PT","ES"]):
        x=880+i*86; d.rounded_rectangle([x,40,x+72,92],26,fill=hexrgb(ACCENT) if i==0 else (255,255,255,22))
        d.text((x+18,54),l,font=font(24,True),fill=hexrgb("#4c0519") if i==0 else hexrgb(TEXT))
    d.text((48,122),TITLE,font=font(46,True),fill=hexrgb(TEXT))
    d.text((48,182),"Downtime cost scenarios · 127.0.0.1:12390",font=font(24),fill=hexrgb(MUTED))
    for i,(label,value) in enumerate(METRICS):
        x=48+i*278; d.rounded_rectangle([x,238,x+254,368],24,fill=(255,255,255,20),outline=(255,255,255,45))
        d.text((x+22,258),label,font=font(17,True),fill=hexrgb(MUTED))
        d.text((x+22,292),value,font=font(40,True),fill=hexrgb(ACCENT))
    d.rounded_rectangle([48,398,1152,700],26,fill=(255,255,255,16),outline=(255,255,255,40))
    mx=max(abs(v) for _,v in BARS) or 1
    for i,(label,v) in enumerate(BARS):
        y=428+i*42; d.text((78,y),label,font=font(21),fill=hexrgb(TEXT))
        w=int(640*abs(v)/mx*progress)
        d.rounded_rectangle([300,y+2,300+640,y+26],12,fill=(255,255,255,28))
        if w>4: d.rounded_rectangle([300,y+2,300+w,y+26],12,fill=hexrgb(ACCENT if v>=0 else ACCENT2))
        d.text((962,y),f"{v:g}",font=font(21,True),fill=hexrgb(TEXT))
    return img
def main():
    os.makedirs(ROOT,exist_ok=True)
    frame(1.0).save(os.path.join(ROOT,"print.png"))
    frames=[frame((i+1)/12) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"demo.gif"),save_all=True,append_images=frames[1:],duration=110,loop=0)
    print("wrote assets/print.png assets/demo.gif")
if __name__=="__main__": main()
