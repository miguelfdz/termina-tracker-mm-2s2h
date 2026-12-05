"""Draw the public edition's original background and icon sheets with Pillow."""
from math import pi, sin
from pathlib import Path
from random import Random
from PIL import Image, ImageDraw, ImageFilter

from import_redesign_icons import build_item_atlas

OUTPUT = Path(__file__).resolve().parent / "public-art"



def song_tiles(rewards):
    # Read the ten plaques in the same order as reward_icons in native/art.c.
    columns = [(65, 307), (356, 596), (649, 891), (944, 1184), (1237, 1478)]
    rows = [(355, 504), (552, 706)]
    with Image.open(OUTPUT.parent / "song-redesigns.png") as source:
        if source.size != (1536, 1024):
            raise ValueError(f"Unexpected song sheet dimensions: {source.size}")
        for row, (top, bottom) in enumerate(rows):
            for column, (left, right) in enumerate(columns):
                tile = source.crop((left, top, right, bottom)).convert("RGBA")
                width, height = tile.size
                mask = Image.new("L", tile.size)
                bevel = 12
                ImageDraw.Draw(mask).polygon([
                    (bevel, 0), (width - bevel - 1, 0), (width - 1, bevel),
                    (width - 1, height - bevel - 1), (width - bevel - 1, height - 1),
                    (bevel, height - 1), (0, height - bevel - 1), (0, bevel),
                ], fill=255)
                tile.putalpha(mask)
                tile.thumbnail((62, 62), Image.Resampling.LANCZOS)
                rewards.paste(tile, (column * 64 + (64 - tile.width) // 2,
                                     row * 64 + (64 - tile.height) // 2))


def draw_rupee():
    # Draw the emerald on a small grid so the facets retain their pixel edges.
    gem = Image.new("RGBA", (21, 38))
    draw = ImageDraw.Draw(gem)
    draw.polygon([(10, 0), (20, 9), (20, 27), (10, 37), (0, 27), (0, 9)], fill="#092a28")
    draw.polygon([(10, 2), (18, 10), (18, 26), (10, 35), (2, 26), (2, 10)], fill="#34c78b")
    draw.polygon([(10, 2), (15, 11), (6, 11), (2, 10)], fill="#c1ffd2")
    draw.polygon([(2, 10), (6, 11), (6, 25), (2, 26)], fill="#67f2ab")
    draw.polygon([(10, 2), (18, 10), (15, 11)], fill="#75e6ad")
    draw.polygon([(15, 11), (18, 10), (18, 26), (15, 25)], fill="#21745e")
    draw.polygon([(6, 11), (15, 11), (15, 25), (6, 25)], fill="#23ab72")
    draw.polygon([(6, 11), (15, 11), (6, 25)], fill="#42d995")
    draw.polygon([(2, 26), (6, 25), (10, 35)], fill="#33a875")
    draw.polygon([(6, 25), (15, 25), (10, 35)], fill="#278f6b")
    draw.polygon([(15, 25), (18, 26), (10, 35)], fill="#185448")
    draw.line([(4, 10), (9, 5)], fill="#eeffe4")
    draw.line([(4, 11), (4, 17)], fill="#d2ffd7")
    draw.point((7, 13), fill="#f7ffe7")

    rupee = Image.new("RGBA", (341, 341))
    rupee.paste(gem.resize((143, 262), Image.Resampling.NEAREST), (99, 37))
    return rupee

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
    build_item_atlas().save(OUTPUT/"item-icons.png",optimize=True)

    rewards=Image.new("RGBA",(320,192))
    song_tiles(rewards)
    with Image.open(OUTPUT.parent/"fairy-upgrades.png") as fairies:
        if fairies.size != (256,64):
            raise ValueError("The custom fairy sheet must contain four 64-pixel tiles")
        rewards.paste(fairies.convert("RGBA"),(0,128))
    rewards.save(OUTPUT/"reward-icons.png",optimize=True)

    draw_rupee().save(OUTPUT/"rupee.png", optimize=True)

if __name__ == "__main__":
    main()
