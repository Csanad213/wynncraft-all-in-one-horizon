"""Builds src/table_items.rs and src/table_ingredients.rs from Wynncraft's public item API.

python3 tools/make_items.py [database.json]   (downloads it when no file is given)
"""
import json, pathlib, re, sys, urllib.request

URL = "https://api.wynncraft.com/v3/item/database?fullResult"
LABELS = {"lootBonus": "loot", "criticalDamageBonus": "criticaldamage"}
SPELL = {"1st": "spellcost1", "2nd": "spellcost2", "3rd": "spellcost3", "4th": "spellcost4"}


def stat(key):
    raw = key.startswith("raw") or key.endswith("Raw")
    name = re.sub(r"^raw|Raw$", "", key)
    spell = SPELL.get(name[:3]) if name.endswith("SpellCost") else None
    return spell or LABELS.get(key) or name.lower(), raw


def clean(name):
    return " ".join("".join(c for c in name if " " <= c <= "~").split())


if len(sys.argv) > 1:
    items = json.load(open(sys.argv[1]))
else:
    items = json.load(urllib.request.urlopen(URL))
rows, ingredients = set(), set()
for item in items:
    name, level = clean(item["displayName"]), item.get("requirements", {}).get("level", 0)
    if item["type"] == "ingredient":
        ingredients.add(f"{name}\t{item['tier'][-1]}\t{level}")
        continue
    if item["type"] not in ("weapon", "armour", "accessory", "tome", "charm"):
        continue
    stats = []
    for key, v in sorted((item.get("identifications") or {}).items()):
        if isinstance(v, dict) and v["min"] != v["max"]:
            label, raw = stat(key)
            stats.append(f"{label}:{'r' if raw else 'p'}:{v['min']}:{v['max']}:{v['raw']}")
    kind = item["type"] if item["type"] in ("tome", "charm") else item["subType"]
    boxed = item.get("dropRestriction") != "never" and not item.get("identified")
    rows.add("\t".join([name, kind, item["tier"], str(level), "box" if boxed else "", ",".join(stats)]))
src = pathlib.Path(__file__).resolve().parent.parent / "src"
for file, lines in (("table_items.rs", rows), ("table_ingredients.rs", ingredients)):
    text = "\n".join(sorted(lines, key=lambda r: r.split("\t")[0].encode())) + "\n"
    (src / file).write_text(f'pub const DATA: &str = r##"{text}"##;\n')
    print(file, len(lines), "rows,", len(text), "bytes")
