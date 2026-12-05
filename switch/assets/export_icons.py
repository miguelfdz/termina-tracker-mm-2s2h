"""Export the bundled artwork as individual files using the native sprite table."""
import re
from pathlib import Path
from shutil import copyfile

from PIL import Image


ASSETS = Path(__file__).resolve().parent
BUNDLED = ASSETS / "public-art"
OUTPUT = ASSETS / "icons"
NATIVE_ART = ASSETS.parent / "native" / "art.c"
ITEM_CELL = 42
REWARD_CELL = 64
REWARD_COLUMNS = 5


def table(source, declaration):
    return source.split(declaration + " = {", 1)[1].split("};", 1)[0]


def save_icon(image, path):
    if not image.getbbox():
        raise ValueError(f"Empty sprite: {path}")
    path.parent.mkdir(parents=True, exist_ok=True)
    image.save(path, optimize=True)


def export_items(source, sheet):
    for line in table(source, "static const Sprite sprites[]").strip().splitlines():
        entry = line.strip().rstrip(",")
        direct = re.fullmatch(r'\{"([a-z0-9-]+)", (\d+), (\d+)\}', entry)
        if direct:
            name, left, top = direct.groups()
            x, y = int(left), int(top)
            category = "items"
        else:
            call = re.fullmatch(
                r'(MASK|BOTTLE|BOSS)\("([a-z0-9-]+)", (\d+)(?:, (\d+))?\)', entry
            )
            if not call:
                raise ValueError(f"Unrecognized sprite table entry: {entry}")
            macro, name, column, row = call.groups()
            category, offset = {
                "MASK": ("masks", 756),
                "BOTTLE": ("bottles", 336),
                "BOSS": ("items", 1302),
            }[macro]
            x = int(column) * ITEM_CELL
            y = offset + int(row or 0) * ITEM_CELL
            if name == "dampes-bottle":
                y = sheet.height - ITEM_CELL
        save_icon(sheet.crop((x, y, x + ITEM_CELL, y + ITEM_CELL)),
                  OUTPUT / category / f"{name}.png")


def export_rewards(source, sheet):
    names = re.findall(r'"([a-z0-9-]+)"', table(source, "static const char *reward_icons[]"))
    for index, name in enumerate(names):
        row, column = divmod(index, REWARD_COLUMNS)
        x, y = column * REWARD_CELL, row * REWARD_CELL
        category = "great-fairies" if "-fairy-" in name else "songs"
        save_icon(sheet.crop((x, y, x + REWARD_CELL, y + REWARD_CELL)),
                  OUTPUT / category / f"{name}.png")


def main():
    source = NATIVE_ART.read_text(encoding="utf-8")
    with Image.open(BUNDLED / "item-icons.png") as sheet:
        export_items(source, sheet)
    with Image.open(BUNDLED / "reward-icons.png") as sheet:
        export_rewards(source, sheet)
    with Image.open(BUNDLED / "rupee.png") as sheet:
        save_icon(sheet.crop((99, 37, 242, 299)), OUTPUT / "rupee.png")
    copyfile(ASSETS / "TerminaTracker.ico", OUTPUT / "app-icon.ico")
    copyfile(ASSETS / "TerminaTracker.jpg", OUTPUT / "app-cover.jpg")


if __name__ == "__main__":
    main()
