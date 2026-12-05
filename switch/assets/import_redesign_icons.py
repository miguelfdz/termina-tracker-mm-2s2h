"""Pack the supplied Termina Tracker redesign into the app's item atlas."""
from collections import deque
from pathlib import Path

from PIL import Image, ImageDraw


CELL = 42
SOURCE = Path(__file__).resolve().with_name("redesign-icons.png")

# Pixel intervals of the tiles on the original 724 × 2172 sheet. Section
# headings, white gutters, and the caption are outside these rectangles.
GRIDS = {
    "items": (
        [(96,201),(205,308),(312,413),(417,520),(524,628)],
        [(71,155),(158,242),(244,327)],
    ),
    "trade": ([(96,185)], [(749,815)]),
    "equipment": (
        [(90,180),(183,270),(274,361),(364,451),(455,542),(545,635)],
        [(1280,1352)],
    ),
    "upgrades": (
        [(94,180),(183,270),(273,360),(364,451),(454,541),(544,633)],
        [(1417,1476),(1478,1536)],
    ),
    "quest": (
        [(128,243),(247,361),(364,479),(482,597)],
        [(1599,1670),(1672,1749)],
    ),
    "dungeon": ([(91,197),(200,307),(310,414),(418,525),(529,634)], [(1813,1891)]),
}

# Destination coordinates are the cells read by native/art.c.
PLACEMENTS = {
    "items": [
        (0,0,0,126), (0,1,42,126),
        (1,0,0,168), (1,1,42,168), (1,4,168,168),
        (2,0,0,210), (2,1,42,210), (2,2,84,210), (2,3,126,210), (2,4,168,210),
    ],
    "trade": [(0,0,0,588)],
    "equipment": [(0,1,42,1008), (0,2,84,1008), (0,5,210,1008)],
    "upgrades": [
        (0,0,0,1134), (0,1,42,1134), (0,2,84,1134), (0,4,168,1134),
        (1,0,0,1176), (1,1,42,1176),
    ],
    "quest": [
        *((0,col,col*CELL,1302) for col in range(4)),
        (1,1,42,1344), (1,2,84,1344), (1,3,126,1344),
    ],
    "dungeon": [(0,3,126,1470)],
}


# Kotake, Romani, the Beaver Brothers, the Goron race, Madame Aroma, and Dampé.
# Dampé occupies an extra row so the legacy bottle positions stay intact.
BOTTLE_CELLS = [(42, 336), (0, 378), (0, 336), (126, 420), (0, 462), (0, 1722)]


def isolate(tile, *, remove_paper=True):
    """Clear the edge-connected matte while retaining dark interior detail."""
    tile = tile.convert("RGBA")
    width, height = tile.size
    color = tile.load()
    seen = bytearray(width * height)
    work = deque((x, y) for x in range(width) for y in (0, height - 1))
    work.extend((x, y) for y in range(1, height - 1) for x in (0, width - 1))
    while work:
        x, y = work.popleft()
        if not (0 <= x < width and 0 <= y < height):
            continue
        index = y * width + x
        if seen[index]:
            continue
        seen[index] = 1
        red, green, blue, _ = color[x, y]
        high = max(red, green, blue)
        low = min(red, green, blue)
        corner = min(x, width - 1 - x, y, height - 1 - y) < 11
        paper = remove_paper and corner and low > 172 and high - low <= 24
        if high > 53 and not paper:
            continue
        color[x, y] = red, green, blue, 0
        work.extend(((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)))
    bounds = tile.getbbox()
    if bounds is None:
        raise ValueError("The crop has no visible artwork")
    sprite = tile.crop(bounds)
    sprite.thumbnail((40, 40), Image.Resampling.LANCZOS)
    cell = Image.new("RGBA", (CELL, CELL))
    cell.paste(sprite, ((CELL - sprite.width) // 2, (CELL - sprite.height) // 2))
    return cell


def build_item_atlas():
    with Image.open(SOURCE) as source:
        if source.size != (724, 2172):
            raise ValueError(f"Unexpected redesign sheet dimensions: {source.size}")
        atlas = Image.new("RGBA", (252, 1722 + CELL))
        for section, placements in PLACEMENTS.items():
            columns, rows = GRIDS[section]
            for row, col, x, y in placements:
                left, right = columns[col]
                top, bottom = rows[row]
                # Trim the antialiased tile rim before removing the matte.
                tile = source.crop((left + 2, top + 2, right - 2, bottom - 2))
                atlas.paste(isolate(tile), (x, y))
    with Image.open(SOURCE.with_name("bottle-redesigns.png")) as source:
        if source.size != (1122, 1402):
            raise ValueError(f"Unexpected bottle sheet dimensions: {source.size}")
        columns = [(148, 493), (628, 974)]
        rows = [(125, 446), (545, 870), (960, 1285)]
        boxes = ((left, top, right, bottom) for top, bottom in rows for left, right in columns)
        for box, destination in zip(boxes, BOTTLE_CELLS):
            atlas.paste(isolate(source.crop(box)), destination)
    # The mask sheet follows the rows and columns in native/art.c.
    with Image.open(SOURCE.with_name("mask-redesigns.png")) as source:
        if source.size != (1774, 887):
            raise ValueError(f"Unexpected mask sheet dimensions: {source.size}")
        columns = [(74, 301), (356, 588), (637, 862), (916, 1142), (1194, 1421), (1474, 1703)]
        rows = [(20, 207), (236, 425), (455, 641), (670, 861)]
        for row, (top, bottom) in enumerate(rows):
            for column, (left, right) in enumerate(columns):
                tile = source.crop((left, top, right, bottom))
                # The curved display frame reaches into the inset corners.
                x, y = tile.width - 1, tile.height - 1
                draw = ImageDraw.Draw(tile)
                for corner in (
                    [(0, 0), (38, 0), (0, 38)],
                    [(x, 0), (x - 38, 0), (x, 38)],
                    [(0, y), (38, y), (0, y - 38)],
                    [(x, y), (x - 56, y), (x, y - 56)],
                ):
                    draw.polygon(corner, fill=(0, 0, 0))
                atlas.paste(isolate(tile, remove_paper=False), (column * CELL, 756 + row * CELL))
    return atlas
