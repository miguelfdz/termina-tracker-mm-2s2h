"""Draw the public edition's original background and icon sheets with Pillow."""
from math import pi, sin
from pathlib import Path
from random import Random
from PIL import Image, ImageDraw, ImageFilter

OUTPUT = Path(__file__).resolve().parent / "public-art"
INK = "#182033"
EDGE = "#c4d6ee"
GOLD = "#f7bf63"

def canvas():
    art = Image.new("RGBA", (96, 96))
    return art, ImageDraw.Draw(art)

def star(draw, x, y, size, color):
    draw.polygon([(x,y-size),(x+size/4,y-size/4),(x+size,y),(x+size/4,y+size/4),
                  (x,y+size),(x-size/4,y+size/4),(x-size,y),(x-size/4,y-size/4)], fill=color)

def shield(draw, color, gem):
    draw.polygon([(48,14),(77,26),(75,59),(65,74),(48,84),(31,74),(21,59),(19,26)],
                 fill=color, outline=EDGE, width=5)
    draw.polygon([(48,23),(64,43),(48,66),(32,43)], fill=gem)
    draw.line([(48,23),(48,60),(32,43)], fill="#fff2d0", width=2)

def heart(draw, piece=True):
    border = [(48,83),(17,54),(10,36),(14,23),(24,17),(37,18),(48,26),
              (59,18),(72,17),(82,23),(86,36),(79,54)]
    draw.polygon(border, fill="#718ec3" if piece else "#de4d5e", outline=EDGE, width=5)
    draw.polygon([(48,70),(24,48),(21,36),(27,29),(38,28),(48,36),
                  (58,28),(69,29),(75,36),(72,48)], fill="#f35662", outline="#ffd1d3", width=2)
    draw.polygon([(48,68),(65,48),(73,36),(70,52)], fill="#b82d50")
    draw.line([(25,40),(28,33),(37,32)], fill="#fff3e9", width=4)

def bottle(draw, color):
    draw.polygon([(40,24),(56,24),(56,37),(68,46),(73,66),(64,77),(48,83),
                  (32,77),(23,66),(28,46),(40,37)], fill="#263651", outline=EDGE, width=4)
    draw.polygon([(28,55),(40,59),(61,56),(68,52),(69,66),(61,75),
                  (48,79),(35,75),(27,65)], fill=color)
    draw.rounded_rectangle((36,15,60,28), 5, fill=GOLD, outline="#fff0b3", width=2)
    draw.arc((31,44,58,69), 150, 270, fill="#f6f8ff", width=3)
    star(draw,58,65,5,"#f6ffe3")

def sword(draw, finish="fairy"):
    blade, grip = {
        "fairy": ("#c2dfec","#8e6ccc"),
        "gilded": ("#e6c874","#865047"),
        "razor": ("#aabfe3","#42688b"),
    }[finish]
    draw.polygon([(36,56),(65,19),(81,15),(77,31),(45,65)], fill=blade, outline="#333e67", width=2)
    draw.line([(45,56),(72,26)],fill="#ffffff",width=3)
    draw.line([(28,53),(50,73)],fill=GOLD,width=7)
    draw.line([(38,63),(24,79)],fill=grip,width=8)
    draw.ellipse((18,73,29,84),fill=GOLD)

def sack(draw, color, marks=0):
    draw.polygon([(32,21),(38,15),(55,20),(64,16),(62,35),(74,49),(80,67),
                  (73,78),(60,83),(34,83),(20,75),(17,64),(24,49),(37,34)],
                 fill=color, outline=GOLD, width=4)
    draw.line([(33,35),(61,35)],fill="#fbdc8c", width=6)
    draw.ellipse((29,50,43,65),fill="#ffffff55")
    for i in range(marks):
        x=48+(i-(marks-1)/2)*11
        draw.ellipse((x-4,67,x+4,75),fill=GOLD)

# Each mask is represented by its own illustrated emblem. The objects,
# silhouettes and decorations form a new set, independent of the game sprites.
MASK_EMBLEMS = [
    ("letter", "#a85756"), ("moon", "#66528d"), ("burst", "#477b7c"),
    ("stone", "#697996"), ("wings", "#a64f81"), ("leaf", "#508778"),
    ("fox", "#ad733e"), ("march", "#4b739a"), ("rabbit", "#be839c"),
    ("frog", "#688d48"), ("scent", "#a3624a"), ("mountain", "#98633b"),
    ("milk", "#a35e61"), ("circus", "#7457a0"), ("key", "#5c8096"),
    ("rings", "#9b6484"), ("eye", "#a46a59"), ("wave", "#547699"),
    ("dance", "#9c678f"), ("bandage", "#828564"), ("hood", "#656080"),
    ("captain", "#516a8b"), ("giant", "#906e47"), ("blade", "#4e7895"),
]
PALE = "#fff0ca"
MINT = "#bde6d4"
ROSE = "#f4b2bd"

def emblem(draw, motif, color):
    if motif == "letter":
        draw.rounded_rectangle((27,35,69,64),5,fill=PALE)
        draw.line([(28,38),(48,52),(68,38)],fill=color,width=4)
    elif motif == "moon":
        draw.ellipse((31,31,67,67),fill=PALE)
        draw.ellipse((43,25,70,55),fill=color)
        star(draw,63,36,6,GOLD)
    elif motif == "burst":
        draw.ellipse((30,42,61,69),fill="#b7e7e2")
        draw.arc((46,33,67,53),180,315,fill=GOLD,width=4)
        star(draw,66,34,10,PALE)
    elif motif == "stone":
        draw.polygon([(24,56),(36,35),(57,30),(70,48),(64,64),(40,69)],fill="#ced9e9")
        draw.polygon([(36,35),(51,48),(40,69),(24,56)],fill="#9eb0c8")
        draw.polygon([(57,30),(70,48),(64,64),(51,48)],fill="#768da6")
    elif motif == "wings":
        for box in [(27,29,47,54),(49,29,69,54),(29,51,47,66),(49,51,67,66)]:
            draw.ellipse(box,fill="#f4d8f1")
        star(draw,48,49,14,GOLD)
    elif motif == "leaf":
        draw.ellipse((38,31,69,61),fill=MINT)
        draw.ellipse((26,44,55,65),fill="#85c5a7")
        draw.line([(31,65),(61,39)],fill=PALE,width=4)
    elif motif == "fox":
        draw.polygon([(25,30),(41,43),(54,43),(71,30),(65,60),(48,68),(31,60)],fill="#ffc989")
        draw.polygon([(32,54),(48,68),(64,54),(48,60)],fill=PALE)
        draw.line([(35,48),(43,52)],fill=color,width=4)
        draw.line([(61,48),(53,52)],fill=color,width=4)
    elif motif == "march":
        draw.line([(40,59),(40,36),(62,31),(62,55)],fill=PALE,width=5)
        draw.ellipse((29,54,43,66),fill=PALE)
        draw.ellipse((51,50,65,62),fill=PALE)
    elif motif == "rabbit":
        draw.ellipse((34,25,46,53),fill=PALE)
        draw.ellipse((50,24,62,53),fill=PALE)
        draw.ellipse((32,44,64,67),fill=PALE)
        draw.ellipse((38,51,42,56),fill=color)
        draw.ellipse((54,51,58,56),fill=color)
        draw.arc((42,52,54,63),0,180,fill=color,width=2)
    elif motif == "frog":
        draw.ellipse((28,38,68,66),fill="#c2e391")
        for x in (37,59):
            draw.ellipse((x-8,31,x+8,47),fill=PALE)
            draw.ellipse((x-3,35,x+3,43),fill=color)
        draw.arc((39,48,57,60),0,180,fill=color,width=3)
    elif motif == "scent":
        draw.arc((29,35,57,64),170,360,fill=PALE,width=5)
        draw.arc((51,28,69,51),180,390,fill=ROSE,width=4)
        draw.ellipse((30,56,39,65),fill=GOLD)
    elif motif == "mountain":
        draw.polygon([(24,65),(48,28),(72,65)],fill="#e9bb8b")
        draw.polygon([(37,46),(48,28),(59,46),(49,42),(44,48)],fill=PALE)
        draw.line([(41,58),(51,55),(59,60)],fill=color,width=3)
    elif motif == "milk":
        draw.polygon([(36,34),(54,34),(64,44),(64,68),(34,68),(34,43)],fill=PALE)
        draw.line([(38,44),(62,44)],fill=color,width=3)
        draw.rounded_rectangle((42,51,56,62),2,fill=ROSE)
    elif motif == "circus":
        draw.polygon([(24,58),(31,34),(48,44),(64,34),(72,58),(48,69)],fill=ROSE)
        draw.polygon([(24,58),(31,34),(48,44),(48,69)],fill=PALE)
        draw.ellipse((35,50,42,55),fill=color)
        draw.ellipse((55,50,62,55),fill=color)
    elif motif == "key":
        draw.ellipse((27,31,45,49),outline=PALE,width=5)
        draw.line([(42,46),(63,65),(69,59)],fill=PALE,width=5)
        draw.line([(56,57),(62,51)],fill=PALE,width=5)
    elif motif == "rings":
        draw.ellipse((28,37,54,65),outline=PALE,width=6)
        draw.ellipse((43,34,69,62),outline=ROSE,width=6)
    elif motif == "eye":
        draw.polygon([(24,49),(35,39),(48,35),(61,39),(72,49),(61,59),(48,63),(35,59)],fill=PALE)
        draw.ellipse((41,42,55,56),fill=color)
        draw.ellipse((45,45,51,52),fill=INK)
    elif motif == "wave":
        draw.line([(24,55),(35,55),(45,41),(56,38),(68,45),(59,45),(55,53),(71,60)],
                  fill=MINT,width=5,joint="curve")
        draw.line([(25,65),(34,62),(43,65),(54,62),(69,65)],fill=PALE,width=3)
    elif motif == "dance":
        draw.line([(28,59),(39,37),(52,57),(62,33),(67,57)],fill=ROSE,width=5,joint="curve")
        star(draw,33,35,6,PALE)
        star(draw,64,63,6,PALE)
    elif motif == "bandage":
        draw.rounded_rectangle((29,32,66,66),8,fill=PALE)
        draw.line([(29,43),(62,35)],fill="#b29a70",width=4)
        draw.line([(31,58),(65,49)],fill="#b29a70",width=4)
        draw.line([(41,48),(53,46)],fill=color,width=4)
    elif motif == "hood":
        draw.polygon([(27,61),(31,40),(47,27),(64,40),(70,62),(57,68),(39,68)],fill="#c7c7e9")
        draw.polygon([(34,49),(48,43),(62,49),(56,61),(40,61)],fill=color)
        draw.line([(41,53),(55,53)],fill=PALE,width=4)
    elif motif == "captain":
        draw.polygon([(27,53),(32,38),(47,31),(64,38),(70,53)],fill=PALE)
        draw.rounded_rectangle((25,52,72,61),4,fill=GOLD)
        star(draw,48,43,8,color)
    elif motif == "giant":
        draw.polygon([(27,66),(33,42),(42,42),(42,33),(54,33),(54,42),(63,42),(69,66)],fill=PALE)
        draw.rounded_rectangle((43,50,53,67),2,fill=color)
        draw.line([(34,48),(60,48)],fill=GOLD,width=2)
    elif motif == "blade":
        draw.polygon([(34,57),(55,34),(69,29),(63,43),(43,63)],fill=MINT)
        draw.line([(32,54),(45,66)],fill=GOLD,width=5)
        draw.line([(38,60),(31,68)],fill=PALE,width=4)
        star(draw,34,35,7,GOLD)

def mask(draw, index):
    motif, color = MASK_EMBLEMS[index]
    if motif in {"rabbit", "captain", "letter", "hood", "giant"}:
        silhouette = [(17,37),(27,20),(69,20),(79,37),(75,67),(61,78),(35,78),(21,67)]
    elif motif in {"leaf", "wings", "fox", "frog", "wave"}:
        silhouette = [(13,35),(29,20),(48,24),(67,20),(83,35),(73,64),(48,82),(23,64)]
    else:
        silhouette = [(18,27),(34,15),(62,15),(78,27),(78,59),(65,76),(48,83),(31,76),(18,59)]
    draw.polygon(silhouette,fill=color,outline="#edd4a6",width=4)
    for x in (23,73):
        draw.ellipse((x-2,48,x+2,52),fill="#fff2cd")
    emblem(draw,motif,color)

def temple(draw, index):
    motif, color = [
        ("leaf", "#3e785d"), ("mountain", "#79608d"),
        ("wave", "#326783"), ("giant", "#88673f"),
    ][index]
    draw.polygon([(48,9),(78,23),(87,47),(77,71),(48,87),(19,71),(9,47),(18,23)],
                 fill="#26324b",outline=GOLD,width=5)
    draw.ellipse((19,19,77,77),fill=color,outline="#cadcf2",width=3)
    emblem(draw,motif,color)

def wallet(draw, color, ocean=False):
    draw.rounded_rectangle((15,27,81,73),10,fill=color,outline=GOLD,width=4)
    draw.line([(19,43),(77,43)],fill="#f5d5a1",width=3)
    draw.rounded_rectangle((55,47,82,62),4,fill="#e6b466",outline="#fff0c7",width=2)
    draw.ellipse((62,51,68,57),fill=color)
    if ocean:
        draw.line([(24,58),(31,55),(41,59),(50,56)],fill=MINT,width=3)

def quiver(draw):
    for x,y in [(34,64),(48,68),(60,67)]:
        draw.line([(x,y),(x+5,19)],fill="#deb981",width=4)
        draw.polygon([(x+5,14),(x,26),(x+10,26)],fill=EDGE)
    draw.polygon([(21,45),(71,45),(62,81),(31,81)],fill="#764951",outline=GOLD,width=4)
    draw.line([(26,54),(68,54)],fill="#ddb47e",width=3)

def wing(draw):
    for l,t,r,b in [(14,23,48,56),(48,23,82,56),(24,46,48,74),(48,46,72,74)]:
        draw.ellipse((l,t,r,b),fill="#e4eaff",outline="#899dcc",width=3)
    draw.ellipse((37,36,59,64),fill="#fff4bd",outline="#ffffff",width=2)
    star(draw,49,50,14,"#f9cf70")

def gem(draw, color="#49dc9e"):
    draw.polygon([(48,13),(69,29),(69,64),(48,84),(27,64),(27,29)],fill=color,outline="#d5fcf0",width=3)
    draw.polygon([(48,16),(48,51),(29,64),(29,30)], fill="#a2f7c6")
    draw.polygon([(48,51),(66,30),(66,63),(48,82)], fill="#277f73")
    star(draw,41,33,9,"#f5ffdf")

def equipment(draw, kind):
    if kind == "bow":
        draw.arc((15,15,80,80), 278, 82, fill=GOLD, width=7)
        draw.line([(54,17),(54,79)],fill=EDGE,width=3)
        draw.line([(29,65),(75,22)],fill="#a5d9d4",width=5)
        draw.polygon([(75,22),(67,22),(74,30)],fill=EDGE)
    elif kind == "bomb":
        draw.ellipse((19,29,80,83),fill="#536998",outline=EDGE,width=4)
        draw.arc((45,12,70,39),180,330,fill=GOLD,width=5)
        star(draw,72,17,9,GOLD)
        draw.arc((29,36,58,64),185,270,fill="#aebce5",width=3)
    elif kind == "keg":
        draw.rounded_rectangle((25,24,71,76),11,fill="#a66b47",outline=GOLD,width=4)
        draw.line([(24,39),(73,39)],fill="#727e99",width=6)
        draw.line([(24,62),(73,62)],fill="#727e99",width=6)
        draw.arc((47,12,66,31),186,359,fill=GOLD,width=4)
        star(draw,65,15,7,PALE)
    elif kind == "crawler":
        draw.polygon([(15,65),(25,37),(65,29),(82,49),(72,64)],fill="#7d8faf",outline=EDGE,width=4)
        for x in (31,64):
            draw.ellipse((x-10,58,x+10,78),fill="#304666",outline=GOLD,width=3)
        star(draw,76,31,8,GOLD)
    elif kind == "instrument":
        draw.ellipse((15,35,71,70),fill="#6296b8",outline=EDGE,width=4)
        draw.polygon([(60,51),(77,40),(85,47),(72,64)],fill="#79b4cd",outline=EDGE,width=3)
        for x,y in [(32,52),(43,47),(54,48),(43,58)]:
            draw.ellipse((x-3,y-3,x+3,y+3),fill=INK)
    elif kind == "hook":
        draw.rounded_rectangle((25,56,64,80),8,fill="#9d704e",outline=GOLD,width=4)
        draw.line([(45,60),(45,33),(60,33)],fill=EDGE,width=6)
        draw.arc((43,13,74,47),190,90,fill="#c0edf0",width=6)
    elif kind == "lens":
        draw.line([(58,58),(77,78)],fill=GOLD,width=10)
        draw.ellipse((19,16,65,62),fill="#5e82a8",outline=EDGE,width=5)
        draw.arc((28,25,58,55),180,300,fill="#bcebf8",width=4)
    elif kind == "camera":
        draw.rounded_rectangle((16,31,80,72),9,fill="#776989",outline=EDGE,width=4)
        draw.ellipse((35,39,61,65),fill="#30465f",outline=GOLD,width=3)
        draw.rounded_rectangle((22,23,42,37),4,fill=GOLD)
    elif kind == "bean":
        draw.ellipse((20,34,75,69),fill="#77bb78",outline="#c9e7a3",width=4)
        draw.arc((30,43,65,63),10,165,fill="#2d6259",width=4)
    elif kind == "token":
        draw.ellipse((14,14,82,82),fill="#ae7632",outline=GOLD,width=5)
        draw.ellipse((26,26,70,70),outline="#f3d6a0",width=3)
        star(draw,48,48,16,"#ffe1a8")
    else:
        shield(draw,"#5c7298","#b7e4de")

def medallion(draw, i):
    colors=["#375c86","#8a526b","#9a653e","#426d86","#47738b","#7e6939","#805269","#427a80","#54765d","#6b527e"]
    draw.ellipse((11,11,85,85),fill="#233148",outline=GOLD,width=4)
    draw.ellipse((19,19,77,77),fill=colors[i],outline="#d7c59c",width=2)
    # Original pictograms, paired with names by the UI.
    if i==0:
        draw.ellipse((34,34,62,62),outline=EDGE,width=4)
        draw.line([(48,39),(48,49),(55,52)],fill=EDGE,width=3)
    elif i==1:
        draw.line([(31,48),(42,48),(47,39),(53,58),(59,48),(66,48)],fill="#ffefd0",width=4)
    elif i==2:
        draw.arc((32,30,64,63),0,180,fill=EDGE,width=5)
        draw.line([(32,48),(32,36)],fill=EDGE,width=5)
        draw.line([(64,48),(64,36)],fill=EDGE,width=5)
    elif i==3:
        draw.line([(29,57),(47,36),(64,51)],fill=EDGE,width=5)
        draw.line([(43,61),(54,48),(66,58)],fill=EDGE,width=4)
    elif i==4:
        draw.polygon([(51,28),(34,50),(47,50),(42,68),(63,44),(51,44)],fill="#ffeeaa")
    elif i==5:
        draw.line([(29,61),(67,61)],fill=EDGE,width=3)
        draw.arc((33,43,63,72),180,359,fill=EDGE,width=4)
        for x,y in [(34,39),(48,35),(62,39)]: star(draw,x,y,5,"#fff2bf")
    elif i==6:
        draw.ellipse((35,30,61,60),fill=EDGE)
        draw.ellipse((43,26,66,55),fill=colors[i])
        star(draw,61,56,5,GOLD)
    elif i==7:
        for y in (39,50,61):
            draw.line([(28,y),(39,y-4),(51,y+3),(65,y-1)],fill=EDGE,width=3)
    elif i==8:
        draw.polygon([(48,27),(65,48),(48,69),(31,48)],outline=EDGE,width=4)
        draw.ellipse((44,44,52,52),fill=EDGE)
    else:
        for x,y in [(37,38),(60,38),(37,60),(60,60)]: star(draw,x,y,7,"#fcdfb9")

def atmosphere():
    w,h=1024,576
    rand=Random(4891)
    layers=[]
    for tw,th,weight in [(7,9,1),(13,28,.50),(27,61,.27),(55,115,.11)]:
        noise=Image.new("L",(tw,th))
        noise.putdata([rand.randrange(256) for _ in range(tw*th)])
        layers.append((noise.resize((w,h),Image.Resampling.BICUBIC).tobytes(),weight))
    pixels=[]
    for idx,vals in enumerate(zip(*(values for values,_ in layers))):
        y=idx//w/h
        x=idx%w/w
        contrast=.27+.87*y**1.8
        cloud=max(0,sum((v-118)*weight for v,(_,weight) in zip(vals,layers))*.9+10)*contrast
        light=(.62+.38*sin(pi*x)**2)
        pixels.append(tuple(round(min(255,max(0,v))) for v in
                            (49+26*y+cloud*.97*light,49+3*y+cloud*.78*light,97+18*y+cloud*.87*light)))
    sky=Image.new("RGB",(w,h))
    sky.putdata(pixels)
    sky.filter(ImageFilter.GaussianBlur(2.8)).save(OUTPUT/"background.png",optimize=True)

def main():
    OUTPUT.mkdir(exist_ok=True)
    atmosphere()
    atlas=Image.new("RGBA",(252,1722))
    for x,y,fn,args in [
        (126,1344,heart,(True,)),(84,1344,heart,(False,)),(126,1470,wing,()),
        (0,126,equipment,("instrument",)),(42,126,equipment,("bow",)),
        (84,1008,sword,("gilded",)),(210,1008,shield,("#684e99","#b9e2f7")),
        (168,1134,quiver,()),(0,1134,sack,("#785342",1)),
        (42,1134,sack,("#8b534d",2)),(84,1134,sack,("#926637",3)),
        (0,1176,wallet,("#68558c",)),(42,1176,wallet,("#447887",True)),
        (168,210,sword,("fairy",)),(84,210,equipment,("lens",)),(126,210,equipment,("hook",)),
        (42,210,equipment,("camera",)),(0,210,equipment,("keg",)),(0,168,equipment,("bomb",)),
        (42,168,equipment,("crawler",)),(168,168,equipment,("bean",)),(0,588,gem,("#6ca5e1",)),
        (42,1344,equipment,("token",)),(42,1008,sword,("razor",)),
    ] + [
        (42*(i%6),756+42*(i//6),mask,(i,)) for i in range(24)
    ] + [
        (42*col,336+42*row,bottle,(color,)) for col,row,color in
        [(0,0,"#77c5d5"),(1,0,"#dd6b83"),(0,1,"#e2cf93"),(3,2,"#daa95a"),(0,3,"#8175c2")]
    ] + [
        (i*42,1302,temple,(i,)) for i in range(4)
    ]:
        art,d=canvas()
        fn(d,*args)
        atlas.paste(art.resize((42,42),Image.Resampling.LANCZOS),(x,y))
    atlas.save(OUTPUT/"item-icons.png",optimize=True)

    rewards=Image.new("RGBA",(320,192))
    for i in range(10):
        art,d=canvas()
        medallion(d,i)
        rewards.paste(art.resize((64,64),Image.Resampling.LANCZOS),(i%5*64,i//5*64))
    with Image.open(OUTPUT.parent/"fairy-upgrades.png") as fairies:
        if fairies.size != (256,64):
            raise ValueError("The custom fairy sheet must contain four 64-pixel tiles")
        rewards.paste(fairies.convert("RGBA"),(0,128))
    rewards.save(OUTPUT/"reward-icons.png",optimize=True)

    art,d=canvas()
    gem(d)
    crop=art.crop(art.getbbox()).resize((143,262),Image.Resampling.LANCZOS)
    rupee=Image.new("RGBA",(341,341))
    rupee.paste(crop,(99,37))
    rupee.save(OUTPUT/"rupee.png",optimize=True)

if __name__ == "__main__":
    main()
