#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = (52, 211, 153)
BG, PANEL, LINE, TXT, MUT = (11, 15, 23), (22, 32, 47), (38, 52, 76), (232, 237, 245), (159, 176, 199)
TITLE = 'Food Origins Timeline'
SUB = 'Trace how tomato, potato, coffee and five more foods travelled the world.'
STATS = [('Years of history', 2526), ('Journey stops', 5), ('Stops by 1600', 3), ('Foods', 8)]
MOTIF = 'map'
N = 1995

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def motif(d, cx, cy, s, phase=0.0):
    import math
    if MOTIF == "map":
        for (x, y, rx, ry) in [(-110, -30, 62, 40), (-30, 42, 44, 58), (52, -42, 78, 44), (96, 38, 46, 34)]:
            d.ellipse([cx+(x-rx)*s, cy+(y-ry)*s, cx+(x+rx)*s, cy+(y+ry)*s], fill=(20, 42, 38), outline=LINE, width=3)
        pts = [(cx-128*s, cy+52*s), (cx-70*s, cy-6*s), (cx-8*s, cy+30*s), (cx+48*s, cy-34*s), (cx+112*s, cy+6*s)]
        for i in range(len(pts)-1):
            for k in range(0, 10, 2):
                x0 = pts[i][0]+(pts[i+1][0]-pts[i][0])*k/10; y0 = pts[i][1]+(pts[i+1][1]-pts[i][1])*k/10
                x1 = pts[i][0]+(pts[i+1][0]-pts[i][0])*(k+1)/10; y1 = pts[i][1]+(pts[i+1][1]-pts[i][1])*(k+1)/10
                d.line([x0, y0-14*s*math.sin(k/10*3.14), x1, y1-14*s*math.sin((k+1)/10*3.14)], fill=ACC, width=max(2, int(4*s)))
        for (x, y) in pts:
            bob = 4*math.sin(phase + x/40)
            d.ellipse([cx+(x-cx)/s*s-9*s, y-9*s+bob*s, cx+(x-cx)/s*s+9*s, y+9*s+bob*s], fill=ACC)
            d.ellipse([x-3.5*s, y-3.5*s+bob*s, x+3.5*s, y+3.5*s+bob*s], fill=BG)
    elif MOTIF == "sunrise":
        for a in range(-75, 76, 15):
            r = math.radians(a-90); L = (96+10*math.sin(phase+a))*s
            d.line([cx+62*s*math.cos(r), cy+34*s+62*s*math.sin(r), cx+L*math.cos(r), cy+34*s+L*math.sin(r)], fill=ACC, width=max(2, int(5*s)))
        d.pieslice([cx-62*s, cy-28*s, cx+62*s, cy+96*s], 180, 360, fill=ACC)
        d.rectangle([cx-150*s, cy+34*s, cx+150*s, cy+44*s], fill=(58, 40, 30))
        for dx in (-96, 0, 96):
            d.ellipse([cx+(dx-34)*s, cy+52*s, cx+(dx+34)*s, cy+76*s], fill=PANEL, outline=ACC, width=3)
            d.ellipse([cx+(dx-12)*s, cy+57*s, cx+(dx+12)*s, cy+71*s], fill=(250, 204, 21))
    elif MOTIF == "garland":
        cols = [ACC, (248, 113, 113), (52, 211, 153), (96, 165, 250)]
        for swag in range(2):
            y0 = cy-78*s+swag*44*s
            pts = []
            for k in range(41):
                x = cx-150*s+300*s*k/40
                y = y0 + 40*s*math.sin(k/40*math.pi)
                pts.append((x, y))
            d.line(pts, fill=(34, 90, 60), width=max(2, int(5*s)))
            for k in range(0, 41, 4):
                x, y = pts[k]; glow = 0.6+0.4*math.sin(phase*2+k)
                r = 7*s*glow+3*s
                d.ellipse([x-r, y-r+6*s, x+r, y+r+6*s], fill=cols[(k//4+swag) % 4])
        d.rectangle([cx-130*s, cy+58*s, cx+130*s, cy+70*s], fill=(58, 40, 30))
        for dx in (-84, -28, 28, 84):
            d.ellipse([cx+(dx-22)*s, cy+74*s, cx+(dx+22)*s, cy+92*s], fill=PANEL, outline=ACC, width=3)
    elif MOTIF == "cards":
        for i, dx in enumerate((-104, 0, 104)):
            lift = 5*math.sin(phase+i*2.1)*s
            x, y = cx+(dx-46)*s, cy-72*s+lift
            d.rounded_rectangle([x, y, x+92*s, y+144*s], radius=12*s, fill=PANEL, outline=ACC, width=3)
            d.rounded_rectangle([x+12*s, y+14*s, x+80*s, y+38*s], radius=6*s, fill=ACC)
            for r in range(4):
                d.rounded_rectangle([x+12*s, y+(54+r*20)*s, x+(80-r*9)*s, y+(62+r*20)*s], radius=3*s, fill=MUT)
    elif MOTIF == "arch":
        d.arc([cx-128*s, cy-96*s, cx+128*s, cy+96*s], 180, 360, fill=ACC, width=max(3, int(10*s)))
        d.line([cx-128*s, cy, cx-128*s, cy+92*s], fill=ACC, width=max(3, int(10*s)))
        d.line([cx+128*s, cy, cx+128*s, cy+92*s], fill=ACC, width=max(3, int(10*s)))
        cols = [ACC, (251, 146, 60), (52, 211, 153), (96, 165, 250), (250, 204, 21)]
        for i, dx in enumerate((-96, -48, 0, 48, 96)):
            x = cx+dx*s
            d.polygon([(x-24*s, cy+34*s), (x+24*s, cy+34*s), (x+18*s, cy+14*s), (x-18*s, cy+14*s)], fill=cols[i])
            d.rectangle([x-18*s, cy+34*s, x+18*s, cy+92*s], fill=PANEL, outline=LINE, width=2)
            d.ellipse([x-8*s, cy+48*s, x+8*s, cy+64*s], fill=cols[i])

def frame(wpx, hpx, phase=0.0, full=True):
    img = Image.new("RGB", (wpx, hpx), BG)
    d = ImageDraw.Draw(img)
    for i in range(160):
        d.line([(wpx-i*3, 0), (wpx, i*2)], fill=tuple(int(BG[c]+(ACC[c]-BG[c])*0.10*(1-i/160)) for c in range(3)))
    d.text((48, 40), f"ara{N}", font=font(30, True), fill=ACC)
    d.text((48, 82), TITLE, font=font(44 if full else 34, True), fill=TXT)
    d.text((48, 140 if full else 128), SUB[:74], font=font(21), fill=MUT)
    for i, lab in enumerate(("EN", "PT", "ES")):
        x = wpx-250+i*66
        d.rounded_rectangle([x, 44, x+56, 84], radius=20, fill=ACC if i == 0 else PANEL, outline=LINE)
        d.text((x+14, 54), lab, font=font(19, True), fill=BG if i == 0 else MUT)
    motif(d, wpx//2, int(hpx*0.52), 1.45 if full else 1.05, phase)
    if full:
        cw = (wpx-96-3*16)//4
        for i, (lab, val) in enumerate(STATS[:4]):
            x = 48+i*(cw+16); y = hpx-168
            d.rounded_rectangle([x, y, x+cw, y+118], radius=18, fill=PANEL, outline=LINE, width=2)
            d.text((x+20, y+18), str(val), font=font(38, True), fill=ACC)
            d.text((x+20, y+72), lab.upper()[:26], font=font(16, True), fill=MUT)
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1280, 800).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(800, 500, phase=i*0.45, full=False) for i in range(14)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=110, loop=0)
    print("assets ok")

if __name__ == "__main__":
    main()
