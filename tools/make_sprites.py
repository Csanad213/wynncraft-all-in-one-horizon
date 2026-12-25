"""Builds src/table_sprites.rs, which item and model Wynncraft shows each item with.

python3 tools/make_sprites.py [items.json]   (downloads it when no file is given)
"""
import json, pathlib, sys, urllib.request
from make_labels import clean

URL = "https://api.wynncraft.com/v3/item/database?fullResult"
CODES = {"potion": "p", "leather_helmet": "h", "leather_chestplate": "c", "leather_leggings": "l", "leather_boots": "b",
         "jack_o_lantern": "j", "pumpkin": "u"}

items = json.load(open(sys.argv[1]) if len(sys.argv) > 1 else urllib.request.urlopen(URL))
rows = {}
for item in items:
    if item["type"] not in ("weapon", "armour", "accessory", "tome", "ingredient"):
        continue
    icon = item["icon"]
    # Skins of player heads would have to come from Mojang's server.
    if icon["format"] == "skin":
        continue
    code = CODES.get(icon["value"]["id"].removeprefix("minecraft:"))
    if not code:
        continue
    model = icon["value"]["customModelData"]
    model = model["rangeDispatch"][0] if isinstance(model, dict) else model
    shown = f"{code}\t{model}"
    rows[(clean(item["displayName"]), item["subType"] if item["type"] != "ingredient" else "ingredient")] = shown
out = pathlib.Path(__file__).resolve().parent.parent / "src" / "table_sprites.rs"
lines = sorted((f"{name}\t{kind}\t{shown}" for (name, kind), shown in rows.items()), key=str.encode)
out.write_text('pub const DATA: &str = r##"' + "\n".join(lines) + '\n"##;\n')
print(len(rows), "rows,", out.stat().st_size, "bytes")
