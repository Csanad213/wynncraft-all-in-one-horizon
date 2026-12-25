"""Builds src/table_gear.rs, the full stats behind the item guide and the build planner.

python3 tools/make_gear.py [items.json]   (downloads it when no file is given)
"""
import json, pathlib, sys, urllib.request
from make_labels import clean, label

URL = "https://api.wynncraft.com/v3/item/database?fullResult"
SKILLS = ("strength", "dexterity", "intelligence", "defence", "agility")
ELEMENTS = ("Earth", "Thunder", "Water", "Fire", "Air")
SPEEDS = ("superSlow", "verySlow", "slow", "normal", "fast", "veryFast", "superFast")


def best(value):
    return value["max"] if isinstance(value, dict) else value


def worst(value):
    return value["min"] if isinstance(value, dict) else value


items = json.load(open(sys.argv[1]) if len(sys.argv) > 1 else urllib.request.urlopen(URL))
rows = set()
for item in items:
    if item["type"] not in ("weapon", "armour", "accessory", "tome"):
        continue
    needs, base, ids = item.get("requirements") or {}, item.get("base") or {}, item.get("identifications") or {}
    hits = [base.get(f"base{element}Damage") for element in ("", *ELEMENTS)]
    stats = [f"{label(k)}:{worst(v)}:{best(v)}" for k, v in sorted(ids.items()) if best(v)]
    speed = item.get("attackSpeed")
    rows.add("\t".join([
        clean(item["displayName"]), item["subType"], item["tier"], str(needs.get("level", 0)),
        ",".join(str(needs.get(skill, 0)) for skill in SKILLS), str(base.get("baseHealth", 0)),
        ",".join(str(base.get(f"base{element}Defence", 0)) for element in ELEMENTS),
        ",".join(f"{h['min']}:{h['max']}" if h else "0:0" for h in hits) if item["type"] == "weapon" else "",
        str(SPEEDS.index(speed)) if speed else "", str(item.get("powderSlots", 0)),
        ",".join(item.get("majorIds") or {}) if isinstance(item.get("majorIds"), (dict, list)) else "",
        ",".join(stats)]))
out = pathlib.Path(__file__).resolve().parent.parent / "src" / "table_gear.rs"
out.write_text('pub const DATA: &str = r##"' + "\n".join(sorted(rows, key=lambda r: (r.split("\t")[0].encode(), r))) + '\n"##;\n')
print(len(rows), "rows,", out.stat().st_size, "bytes")
